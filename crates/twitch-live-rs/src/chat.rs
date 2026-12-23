use std::collections::{HashMap, HashSet};
use std::time::Duration;

use streaming_core_rs::socket::{self, Actions, Options, Protocol};

use crate::{Connection, Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Permission {
    Everyone,
    Broadcaster,
    Moderator,
    Vip,
    Subscriber,
    Founder,
    Partner,
    PrimeOrTurbo,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub message_id: String,
    pub user_id: String,
    pub user_login: String,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChatMessage {
    pub id: String,
    pub channel: String,
    pub channel_id: String,
    pub user_id: String,
    pub login: String,
    pub display_name: String,
    pub text: String,
    pub bits: Option<u64>,
    pub reply: Option<Reply>,
    pub permissions: HashSet<Permission>,
}

pub struct TwitchChat;

impl TwitchChat {
    /// 로그인 없는 읽기 전용
    pub async fn connect(channel_login: &str) -> Result<Connection<ChatMessage, String>> {
        Self::open(channel_login, None).await
    }

    /// `chat:read`, `chat:edit` 권한 토큰으로 접속. 전송은 `connection.command(text)`.
    pub async fn connect_as(
        channel_login: &str,
        user_login: &str,
        access_token: &str,
    ) -> Result<Connection<ChatMessage, String>> {
        let auth = (clean_login(user_login)?, access_token.to_owned());
        if access_token.contains(['\r', '\n', ' ']) {
            return Err(Error::InvalidArgument("invalid access token".into()));
        }
        Self::open(channel_login, Some(auth)).await
    }

    async fn open(
        channel: &str,
        auth: Option<(String, String)>,
    ) -> Result<Connection<ChatMessage, String>> {
        let protocol = Irc { channel: clean_login(channel)?, auth };
        socket::connect(protocol, Options::default()).await
    }
}

fn clean_login(login: &str) -> Result<String> {
    let login = login.trim_start_matches('#').to_ascii_lowercase();
    if login.is_empty() || !login.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(Error::InvalidArgument(format!("invalid login: {login}")));
    }
    Ok(login)
}

struct Irc {
    channel: String,
    auth: Option<(String, String)>,
}

impl Protocol for Irc {
    type Message = ChatMessage;
    type Command = String;

    async fn url(&mut self) -> Result<String> {
        Ok("wss://irc-ws.chat.twitch.tv:443".into())
    }

    fn on_open(&mut self, actions: &mut Actions<ChatMessage>) {
        actions.send.push("CAP REQ :twitch.tv/tags twitch.tv/commands".into());
        match &self.auth {
            Some((login, token)) => {
                let token = token.trim_start_matches("oauth:");
                actions.send.push(format!("PASS oauth:{token}"));
                actions.send.push(format!("NICK {login}"));
            }
            None => actions.send.push("NICK justinfan24601".into()),
        }
        actions.send.push(format!("JOIN #{}", self.channel));
    }

    fn on_text(&mut self, text: &str, actions: &mut Actions<ChatMessage>) -> Result<()> {
        for line in text.lines().filter_map(parse_line) {
            match line.command {
                "PING" => actions.send.push(format!("PONG :{}", line.trailing)),
                "ROOMSTATE" => actions.ready = true,
                "RECONNECT" => actions.close = Some("server asked to reconnect".into()),
                "NOTICE" if line.trailing.contains("authentication failed") => {
                    return Err(Error::Unauthorized { status: 401, message: line.trailing.into() });
                }
                "PRIVMSG" => actions.emit.push(to_message(line)),
                _ => {}
            }
        }
        Ok(())
    }

    fn keepalive(&self) -> Option<Duration> {
        Some(Duration::from_secs(30))
    }

    fn on_command(&mut self, text: String, actions: &mut Actions<ChatMessage>) -> Result<()> {
        if self.auth.is_none() {
            return Err(Error::MissingAuth("anonymous chat is read-only".into()));
        }
        // 줄바꿈으로 다른 IRC 명령을 끼워 넣는 것 차단
        if text.trim().is_empty() || text.contains(['\r', '\n']) || text.chars().count() > 500 {
            return Err(Error::InvalidArgument("message must be one line, 1..=500 chars".into()));
        }
        actions.send.push(format!("PRIVMSG #{} :{text}", self.channel));
        Ok(())
    }
}

struct Line<'a> {
    tags: HashMap<&'a str, String>,
    nick: &'a str,
    command: &'a str,
    target: &'a str,
    trailing: &'a str,
}

fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some(':') => out.push(';'),
            Some('s') => out.push(' '),
            Some('r') => out.push('\r'),
            Some('n') => out.push('\n'),
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

fn parse_line(mut line: &str) -> Option<Line<'_>> {
    let mut tags = HashMap::new();
    if let Some(rest) = line.strip_prefix('@') {
        let (raw, rest) = rest.split_once(' ')?;
        tags = raw
            .split(';')
            .filter_map(|t| t.split_once('='))
            .map(|(k, v)| (k, unescape(v)))
            .collect();
        line = rest;
    }
    let mut nick = "";
    if let Some(rest) = line.strip_prefix(':') {
        let (prefix, rest) = rest.split_once(' ')?;
        nick = prefix.split('!').next().unwrap_or_default();
        line = rest;
    }
    let (head, trailing) = line.split_once(" :").unwrap_or((line, ""));
    let mut words = head.split_whitespace();
    let command = words.next()?;
    let target = words.next().unwrap_or_default();
    Some(Line { tags, nick, command, target, trailing })
}

fn to_message(line: Line<'_>) -> ChatMessage {
    let tag = |key: &str| line.tags.get(key).cloned().unwrap_or_default();
    let mut permissions = HashSet::from([Permission::Everyone]);
    for badge in tag("badges").split(',') {
        permissions.extend(match badge.split('/').next().unwrap_or_default() {
            "broadcaster" => Some(Permission::Broadcaster),
            "moderator" => Some(Permission::Moderator),
            "vip" => Some(Permission::Vip),
            "subscriber" => Some(Permission::Subscriber),
            "founder" => Some(Permission::Founder),
            "partner" => Some(Permission::Partner),
            "premium" | "turbo" => Some(Permission::PrimeOrTurbo),
            _ => None,
        });
    }
    let reply = line.tags.get("reply-parent-msg-id").map(|id| Reply {
        message_id: id.clone(),
        user_id: tag("reply-parent-user-id"),
        user_login: tag("reply-parent-user-login"),
        text: tag("reply-parent-msg-body"),
    });
    let display_name = tag("display-name");
    ChatMessage {
        id: tag("id"),
        channel: line.target.trim_start_matches('#').into(),
        channel_id: tag("room-id"),
        user_id: tag("user-id"),
        login: line.nick.into(),
        display_name: if display_name.is_empty() { line.nick.into() } else { display_name },
        text: line.trailing.into(),
        bits: tag("bits").parse().ok(),
        reply,
        permissions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_privmsg_with_tags() {
        let mut irc = Irc { channel: "ch".into(), auth: None };
        let mut a = Actions::default();
        irc.on_text(
            "@badges=moderator/1;display-name=Nick;room-id=9;user-id=1;reply-parent-msg-id=p;\
             reply-parent-msg-body=a\\sb;id=m :nick!nick@nick.tmi.twitch.tv PRIVMSG #ch :hi :)\r\n\
             PING :tmi.twitch.tv",
            &mut a,
        )
        .unwrap();
        let m = &a.emit[0];
        assert_eq!(
            (m.text.as_str(), m.display_name.as_str(), m.channel.as_str()),
            ("hi :)", "Nick", "ch")
        );
        assert!(m.permissions.contains(&Permission::Moderator));
        assert_eq!(m.reply.as_ref().unwrap().text, "a b");
        assert_eq!(a.send, ["PONG :tmi.twitch.tv"]);
    }

    #[test]
    fn refuses_injection_and_anonymous_send() {
        let mut a = Actions::default();
        let mut anonymous = Irc { channel: "ch".into(), auth: None };
        assert!(anonymous.on_command("x".into(), &mut a).is_err());
        let mut irc = Irc { channel: "ch".into(), auth: Some(("me".into(), "t".into())) };
        assert!(irc.on_command("a\r\nQUIT".into(), &mut a).is_err());
        assert!(a.send.is_empty());
    }
}
