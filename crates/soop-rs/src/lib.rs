#![doc = include_str!("../README.md")]

use std::collections::VecDeque;
use std::time::Duration;

use serde_json::Value;
use streaming_core_rs::socket::{self, Actions, Options, Protocol};
pub use streaming_core_rs::{Connection, Error, Event, Result};
use tokio::time::Instant;

const ESC: &str = "\u{1b}\t";
const F: char = '\u{c}';

const PING: &str = "0000";
const CONNECT: &str = "0001";
const JOIN: &str = "0002";
const CHAT: &str = "0005";
const BALLOON: &str = "0018";

/// 후원 뒤에 따라오는 메시지를 기다리는 시간.
const DONATION_WAIT: Duration = Duration::from_secs(1);

#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub id: String,
    pub nickname: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Chat {
    pub streamer_id: String,
    pub user: User,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Donation {
    pub streamer_id: String,
    pub donor: User,
    /// 원 단위(별풍선 × 100). [`Builder::balloon_count`]를 켜면 별풍선 개수.
    pub amount: u64,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SoopEvent {
    Chat(Chat),
    Donation(Donation),
}

#[derive(Clone, Default)]
pub struct LiveInfo {
    pub chat_domain: String,
    pub chat_no: String,
    pub ftk: String,
    pub title: String,
    pub streamer_id: String,
    pub streamer_nickname: String,
    pub broadcast_no: String,
    pub chat_ip: String,
    /// WebSocket(wss) 포트. 서버가 알려 준 값 + 1
    pub chat_port: u16,
    pub ct_ip: String,
    pub ct_port: String,
    pub gw_ip: String,
    pub gw_port: String,
}

impl std::fmt::Debug for LiveInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LiveInfo")
            .field("streamer_id", &self.streamer_id)
            .field("title", &self.title)
            .field("chat_domain", &self.chat_domain)
            .finish_non_exhaustive()
    }
}

pub async fn live_info(streamer_id: &str) -> Result<LiveInfo> {
    let valid = !streamer_id.is_empty()
        && streamer_id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !valid {
        return Err(Error::InvalidArgument(format!("invalid streamer id: {streamer_id}")));
    }
    let form = [
        ("bid", streamer_id),
        ("type", "live"),
        ("pwd", ""),
        ("player_type", "html5"),
        ("stream_type", "common"),
        ("quality", "HD"),
        ("mode", "landing"),
        ("is_revive", "false"),
        ("from_api", "0"),
    ];
    let body: Value = reqwest::Client::builder()
        .user_agent(
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) \
             Chrome/122.0.0.0 Safari/537.36",
        )
        .timeout(Duration::from_secs(15))
        .build()?
        .post("https://live.sooplive.co.kr/afreeca/player_live_api.php")
        .query(&[("bjid", streamer_id)])
        .form(&form)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    parse_live_info(&body)
}

fn parse_live_info(body: &Value) -> Result<LiveInfo> {
    let channel = &body["CHANNEL"];
    if !channel.is_object() {
        return Err(Error::Parse("no CHANNEL in the response".into()));
    }
    let text = |key: &str| match &channel[key] {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    };
    let port: Option<u16> = text("CHPT").parse().ok().and_then(|p: u16| p.checked_add(1));
    match (text("CHDOMAIN"), port) {
        (domain, Some(chat_port)) if !domain.is_empty() => Ok(LiveInfo {
            chat_domain: domain.to_ascii_lowercase(),
            chat_no: text("CHATNO"),
            ftk: text("FTK"),
            title: text("TITLE"),
            streamer_id: text("BJID"),
            streamer_nickname: text("BJNICK"),
            broadcast_no: text("BNO"),
            chat_ip: text("CHIP"),
            chat_port,
            ct_ip: text("CTIP"),
            ct_port: text("CTPT"),
            gw_ip: text("GWIP"),
            gw_port: text("GWPT"),
        }),
        _ => Err(Error::NotLive("the channel is not broadcasting".into())),
    }
}

#[derive(Debug, Clone)]
pub struct Builder {
    streamer_id: String,
    balloon_count: bool,
    options: Options,
}

impl Builder {
    /// `true`면 금액 대신 별풍선 개수 반환
    pub fn balloon_count(mut self, enabled: bool) -> Self {
        self.balloon_count = enabled;
        self
    }

    pub fn auto_reconnect(mut self, enabled: bool) -> Self {
        self.options.auto_reconnect = enabled;
        self
    }

    pub async fn connect(self) -> Result<Connection<SoopEvent>> {
        let protocol = SoopProtocol::new(self.streamer_id, self.balloon_count);
        socket::connect(protocol, self.options).await
    }
}

pub struct Soop;

impl Soop {
    pub fn builder(streamer_id: impl Into<String>) -> Builder {
        Builder {
            streamer_id: streamer_id.into(),
            balloon_count: false,
            options: Options::default(),
        }
    }

    pub async fn connect(streamer_id: impl Into<String>) -> Result<Connection<SoopEvent>> {
        Self::builder(streamer_id).connect().await
    }
}

struct SoopProtocol {
    requested_id: String,
    balloon_count: bool,
    live: LiveInfo,
    pending: VecDeque<(Instant, Donation)>,
    last_ping: Instant,
}

fn packet(command: &str, data: &str) -> String {
    format!("{ESC}{command}{:06}00{data}", data.len())
}

impl SoopProtocol {
    fn new(requested_id: String, balloon_count: bool) -> Self {
        Self {
            requested_id,
            balloon_count,
            live: LiveInfo::default(),
            pending: VecDeque::new(),
            last_ping: Instant::now(),
        }
    }

    fn flush(&mut self, actions: &mut Actions<SoopEvent>, all: bool) {
        while let Some((at, _)) = self.pending.front() {
            if !all && at.elapsed() < DONATION_WAIT {
                break;
            }
            if let Some((_, donation)) = self.pending.pop_front() {
                actions.emit.push(SoopEvent::Donation(donation));
            }
        }
    }
}

impl Protocol for SoopProtocol {
    type Message = SoopEvent;
    type Command = std::convert::Infallible;

    fn subprotocol(&self) -> Option<&'static str> {
        Some("chat")
    }

    async fn url(&mut self) -> Result<String> {
        self.live = live_info(&self.requested_id).await?;
        Ok(format!(
            "wss://{}:{}/Websocket/{}",
            self.live.chat_domain, self.live.chat_port, self.live.streamer_id
        ))
    }

    fn on_open(&mut self, actions: &mut Actions<SoopEvent>) {
        self.last_ping = Instant::now();
        actions.send.push(packet(CONNECT, &format!("{F}{F}{F}16{F}")));
    }

    fn on_text(&mut self, text: &str, actions: &mut Actions<SoopEvent>) -> Result<()> {
        let text = text.replace(ESC, "");
        let mut parts = text.split(F);
        let Some(command) = parts.next().and_then(|header| header.get(..4)) else {
            return Ok(());
        };
        let data: Vec<&str> = parts.collect();
        match command {
            CONNECT if text == packet(CONNECT, &format!("{F}{F}16|0{F}")).replace(ESC, "") => {
                actions
                    .send
                    .push(packet(JOIN, &format!("{F}{}{F}{F}{F}{F}{F}", self.live.chat_no)));
                actions.ready = true;
            }
            // [bj, 후원자 id, 닉네임, 개수, ...]
            BALLOON => {
                let [_, id, nickname, count, ..] = data.as_slice() else {
                    return Err(Error::Parse("short donation packet".into()));
                };
                let count: u64 = count
                    .parse()
                    .map_err(|_| Error::Parse(format!("bad balloon count: {count}")))?;
                let donation = Donation {
                    streamer_id: self.live.streamer_id.clone(),
                    donor: User { id: (*id).into(), nickname: (*nickname).into() },
                    amount: if self.balloon_count { count } else { count.saturating_mul(100) },
                    message: String::new(),
                };
                self.pending.push_back((Instant::now(), donation));
            }
            // [메시지, 사용자 id, _, _, _, 닉네임, ...]
            CHAT => {
                let [message, id, _, _, _, nickname, ..] = data.as_slice() else {
                    return Err(Error::Parse("short chat packet".into()));
                };
                let waiting = self.pending.iter().position(|(_, d)| d.donor.id == *id);
                if let Some((_, mut donation)) = waiting.and_then(|i| self.pending.remove(i)) {
                    donation.message = (*message).into();
                    actions.emit.push(SoopEvent::Donation(donation));
                } else {
                    actions.emit.push(SoopEvent::Chat(Chat {
                        streamer_id: self.live.streamer_id.clone(),
                        user: User { id: (*id).into(), nickname: (*nickname).into() },
                        message: (*message).into(),
                    }));
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn tick(&self) -> Duration {
        Duration::from_millis(200)
    }

    fn on_tick(&mut self, actions: &mut Actions<SoopEvent>) {
        self.flush(actions, false);
        if self.last_ping.elapsed() >= Duration::from_secs(60) {
            self.last_ping = Instant::now();
            actions.send.push(packet(PING, &F.to_string()));
        }
    }

    fn on_disconnect(&mut self, actions: &mut Actions<SoopEvent>) {
        self.flush(actions, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(command: &str, fields: &[&str]) -> String {
        let data: String = fields.iter().map(|f| format!("{F}{f}")).collect();
        packet(command, &data)
    }

    fn feed(protocol: &mut SoopProtocol, text: &str) -> Vec<SoopEvent> {
        let mut actions = Actions::default();
        protocol.on_text(text, &mut actions).unwrap();
        actions.emit
    }

    #[test]
    fn packets_match_the_java_client() {
        assert_eq!(
            packet(CONNECT, "\u{c}\u{c}\u{c}16\u{c}"),
            "\u{1b}\t000100000600\u{c}\u{c}\u{c}16\u{c}"
        );
    }

    #[test]
    fn only_successful_connect_marks_ready() {
        let mut p = SoopProtocol::new("bj".into(), false);
        let mut a = Actions::default();
        p.on_text(&packet(CONNECT, &format!("{F}{F}16|1{F}")), &mut a).unwrap();
        assert!(!a.ready && a.send.is_empty());
        p.on_text(&packet(CONNECT, &format!("{F}{F}16|0{F}")), &mut a).unwrap();
        assert!(a.ready);
        assert_eq!(a.send.len(), 1);
    }

    #[test]
    fn donation_is_merged_with_its_message() {
        let mut p = SoopProtocol::new("bj".into(), false);
        assert!(feed(&mut p, &frame(BALLOON, &["bj", "u1", "닉", "5", "0"])).is_empty());
        let events = feed(&mut p, &frame(CHAT, &["응원", "u1", "0", "0", "0", "닉"]));
        assert!(
            matches!(&events[..], [SoopEvent::Donation(d)] if d.amount == 500 && d.message == "응원")
        );
    }

    #[test]
    fn same_nickname_does_not_merge_different_users() {
        let mut p = SoopProtocol::new("bj".into(), false);
        feed(&mut p, &frame(BALLOON, &["bj", "u1", "닉", "5"]));
        let events = feed(&mut p, &frame(CHAT, &["안녕", "u2", "0", "0", "0", "닉"]));
        assert!(matches!(&events[..], [SoopEvent::Chat(c)] if c.user.id == "u2"));
    }

    #[test]
    fn donations_without_messages_are_not_lost() {
        let mut p = SoopProtocol::new("bj".into(), true);
        feed(&mut p, &frame(BALLOON, &["bj", "u1", "닉", "5"]));
        feed(&mut p, &frame(BALLOON, &["bj", "u1", "닉", "7"]));
        let mut actions = Actions::default();
        p.on_disconnect(&mut actions);
        assert_eq!(actions.emit.len(), 2);
    }

    #[test]
    fn offline_channel_is_not_live() {
        let body = serde_json::json!({ "CHANNEL": { "RESULT": 0 } });
        assert!(matches!(parse_live_info(&body), Err(Error::NotLive(_))));
    }
}
