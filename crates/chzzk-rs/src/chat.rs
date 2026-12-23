//! 비공식 실시간 채팅.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use streaming_core_rs::socket::{self, Actions, Options, Protocol};
use streaming_core_rs::{Connection, Error, Event, Result};

use crate::Chzzk;
use crate::http::{Auth, decode};
use crate::models::lenient;

const PING: i64 = 0;
const PONG: i64 = 10000;
const CONNECT: i64 = 100;
const CONNECTED: i64 = 10100;
const REQUEST_RECENT: i64 = 5101;
const RECENT: i64 = 15101;
const SEND_CHAT: i64 = 3101;
const CHAT: i64 = 93101;
const DONATION: i64 = 93102;

const TYPE_TEXT: i64 = 1;
const TYPE_DONATION: i64 = 10;
const TYPE_SUBSCRIPTION: i64 = 11;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SubscriptionBadge {
    #[serde(rename = "accmulativeMonth", deserialize_with = "lenient")]
    pub accumulative_month: u32,
    #[serde(deserialize_with = "lenient")]
    pub tier: u32,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct StreamingProperty {
    pub subscription: Option<SubscriptionBadge>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChatProfile {
    pub nickname: String,
    pub profile_image_url: Option<String>,
    pub user_role_code: Option<String>,
    pub verified_mark: bool,
    pub streaming_property: Option<StreamingProperty>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChatExtras {
    pub emojis: Value,
    pub os_type: Option<String>,
    pub donation_type: Option<String>,
    #[serde(deserialize_with = "lenient")]
    pub pay_amount: i64,
    #[serde(deserialize_with = "lenient")]
    pub month: u32,
    pub tier_name: String,
    #[serde(deserialize_with = "lenient")]
    pub duration_time: i64,
    pub mission_donation_id: Option<String>,
    pub mission_created_time: Option<String>,
    pub mission_end_time: Option<String>,
    pub mission_text: Option<String>,
    pub status: Option<String>,
    pub success: bool,
}

impl ChatExtras {
    pub fn emoji_map(&self) -> impl Iterator<Item = (&str, &str)> {
        self.emojis
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(id, url)| Some((id.as_str(), url.as_str()?)))
    }
}

#[derive(Debug, Clone)]
pub struct ChatMessage {
    pub user_id: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub profile: Option<ChatProfile>,
    pub extras: Option<ChatExtras>,
    pub type_code: i64,
    pub raw: Value,
}

impl ChatMessage {
    pub fn nickname(&self) -> Option<&str> {
        self.profile.as_ref().map(|p| p.nickname.as_str())
    }
}

#[derive(Debug, Clone)]
pub enum ChatEvent {
    Message(ChatMessage),
    Donation { message: ChatMessage, amount: u64, donation_type: Option<String> },
    Subscription { message: ChatMessage, months: u32, tier_name: String },
    RecentChats { events: Vec<ChatEvent>, user_count: u64 },
}

#[derive(Debug)]
enum Command {
    Send(String),
    Recent(u32),
}

struct Session {
    chat_channel_id: String,
    access_token: String,
    extra_token: Option<String>,
    user_id: String,
    session_id: Option<String>,
    last_ping: tokio::time::Instant,
    last_activity: tokio::time::Instant,
}

struct ChatProtocol {
    chzzk: Chzzk,
    channel_id: String,
    session: Option<Session>,
}

impl Protocol for ChatProtocol {
    type Message = ChatEvent;
    type Command = Command;

    async fn url(&mut self) -> Result<String> {
        let chat_channel_id = self.chzzk.lives().chat_channel_id(&self.channel_id).await?;
        let user_id = if self.chzzk.is_anonymous() {
            String::new()
        } else {
            self.chzzk.users().me().await?.user_id.unwrap_or_default()
        };
        let url = format!("{}/v1/chats/access-token", self.chzzk.http.base.game);
        let query = [("channelId", chat_channel_id.clone()), ("chatType", "STREAMING".to_owned())];
        let content = self.chzzk.http.get(&url, &query, Auth::Bearer).await?;
        let access_token = content["accessToken"]
            .as_str()
            .ok_or_else(|| Error::Unavailable("the chat access token is missing".into()))?
            .to_owned();
        let extra_token = content["extraToken"].as_str().map(str::to_owned);
        let server = server_number(&chat_channel_id);
        let now = tokio::time::Instant::now();
        self.session = Some(Session {
            chat_channel_id,
            access_token,
            extra_token,
            user_id,
            session_id: None,
            last_ping: now,
            last_activity: now,
        });
        Ok(format!("wss://kr-ss{server}.chat.naver.com/chat"))
    }

    fn on_open(&mut self, actions: &mut Actions<ChatEvent>) {
        if let Some(s) = &self.session {
            let can_send = !self.chzzk.is_anonymous();
            actions.send.push(connect_frame(
                &s.chat_channel_id,
                &s.access_token,
                &s.user_id,
                can_send,
            ));
        }
    }

    fn on_text(&mut self, text: &str, actions: &mut Actions<ChatEvent>) -> Result<()> {
        match parse(text)? {
            Frame::Ping => actions.send.push(heartbeat_frame(PONG)),
            Frame::Connected(session_id) => {
                if let Some(s) = &mut self.session {
                    s.session_id = Some(session_id);
                }
                actions.ready = true;
            }
            Frame::Rejected(code, message) => {
                return Err(Error::Rejected(format!("chat connection refused: {code} {message}")));
            }
            Frame::Events(events) => {
                if let Some(s) = &mut self.session {
                    s.last_activity = tokio::time::Instant::now();
                }
                actions.emit.extend(events);
            }
            Frame::Recent(event) => actions.emit.push(event),
            Frame::Ignored => {}
        }
        Ok(())
    }

    fn on_tick(&mut self, actions: &mut Actions<ChatEvent>) {
        let Some(s) = self.session.as_mut().filter(|s| s.session_id.is_some()) else { return };
        if s.last_ping.elapsed() >= Duration::from_secs(60)
            || s.last_activity.elapsed() >= Duration::from_secs(20)
        {
            actions.send.push(heartbeat_frame(PING));
            s.last_ping = tokio::time::Instant::now();
            s.last_activity = s.last_ping;
        }
    }

    fn on_command(&mut self, command: Command, actions: &mut Actions<ChatEvent>) -> Result<()> {
        let session = self.session.as_ref();
        let Some((s, sid)) = session.and_then(|s| Some((s, s.session_id.as_deref()?))) else {
            return Err(Error::Unavailable("not connected".into()));
        };
        actions.send.push(match command {
            Command::Send(content) => {
                let extra_token = s.extra_token.as_deref().ok_or_else(|| {
                    Error::Unavailable("the chat extra token is missing".into())
                })?;
                let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
                send_frame(
                    &s.chat_channel_id,
                    &self.channel_id,
                    sid,
                    extra_token,
                    &content,
                    now.as_millis() as u64,
                )
            }
            Command::Recent(count) => recent_frame(&s.chat_channel_id, sid, count),
        });
        Ok(())
    }

    fn on_disconnect(&mut self, _actions: &mut Actions<ChatEvent>) {
        self.session = None;
    }
}

#[derive(Debug)]
pub struct ChatConnection {
    inner: Connection<ChatEvent, Command>,
    chzzk: Chzzk,
}

impl ChatConnection {
    pub async fn next(&mut self) -> Option<Event<ChatEvent>> {
        self.inner.next().await
    }

    pub async fn send(&self, content: impl Into<String>) -> Result<()> {
        self.chzzk.http.require_login("send chat")?;
        self.inner.command(Command::Send(content.into())).await
    }

    /// 최근 채팅 요청. 결과는 [`ChatEvent::RecentChats`]
    pub async fn request_recent_chats(&self, count: u32) -> Result<()> {
        if !(1..=50).contains(&count) {
            return Err(Error::InvalidArgument(format!("count must be in 1..=50: {count}")));
        }
        self.inner.command(Command::Recent(count)).await
    }

    pub async fn close(self) {
        self.inner.close().await;
    }
}

impl Chzzk {
    /// 채널 채팅에 연결. 방송 이력이 있는 채널은 익명 읽기 가능
    pub async fn connect_chat(&self, channel_id: impl Into<String>) -> Result<ChatConnection> {
        self.connect_chat_with(channel_id, Options::default()).await
    }

    pub async fn connect_chat_with(
        &self,
        channel_id: impl Into<String>,
        options: Options,
    ) -> Result<ChatConnection> {
        let protocol =
            ChatProtocol { chzzk: self.clone(), channel_id: channel_id.into(), session: None };
        let inner = socket::connect(protocol, options).await?;
        Ok(ChatConnection { inner, chzzk: self.clone() })
    }
}

fn server_number(chat_channel_id: &str) -> u32 {
    let sum: u32 = chat_channel_id.chars().map(u32::from).sum();
    sum % 9 + 1
}

fn connect_frame(chat_channel_id: &str, token: &str, user_id: &str, can_send: bool) -> String {
    json!({
        "cid": chat_channel_id, "svcid": "game", "ver": "3", "cmd": CONNECT, "tid": 1,
        "bdy": {
            "accTkn": token,
            "auth": if can_send { "SEND" } else { "READ" },
            "devName": "Google Chrome/141.0.0.0", "devType": 2001, "libVer": "4.9.3",
            "locale": "ko-KR", "osVer": "Windows/10", "timezone": "Asia/Seoul", "uid": user_id,
        }
    })
    .to_string()
}

fn heartbeat_frame(command: i64) -> String {
    json!({ "cmd": command, "ver": "3" }).to_string()
}

fn recent_frame(chat_channel_id: &str, session_id: &str, count: u32) -> String {
    json!({
        "cid": chat_channel_id, "svcid": "game", "ver": "3", "cmd": REQUEST_RECENT, "tid": 2,
        "sid": session_id, "bdy": { "recentMessageCount": count }
    })
    .to_string()
}

fn send_frame(
    chat_channel_id: &str,
    channel_id: &str,
    sid: &str,
    extra_token: &str,
    content: &str,
    at: u64,
) -> String {
    let extras = json!({
        "chatType": "STREAMING",
        "osType": "PC",
        "extraToken": extra_token,
        "streamingChannelId": channel_id,
        "emojis": {}
    });
    json!({
        "cid": chat_channel_id, "svcid": "game", "ver": "3", "cmd": SEND_CHAT, "tid": 3,
        "sid": sid, "retry": false,
        "bdy": { "extras": extras.to_string(), "msg": content, "msgTime": at, "msgTypeCode": TYPE_TEXT }
    })
    .to_string()
}

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
enum Frame {
    Ping,
    Connected(String),
    Rejected(i64, String),
    Events(Vec<ChatEvent>),
    Recent(ChatEvent),
    Ignored,
}

fn parse(text: &str) -> Result<Frame> {
    let root: Value = serde_json::from_str(text)?;
    Ok(match root["cmd"].as_i64() {
        Some(PING) => Frame::Ping,
        Some(CONNECTED) => match root["retCode"].as_i64().unwrap_or(0) {
            0 => Frame::Connected(root["bdy"]["sid"].as_str().unwrap_or_default().into()),
            code => Frame::Rejected(code, root["retMsg"].as_str().unwrap_or_default().into()),
        },
        Some(CHAT | DONATION) => match root["bdy"].as_array() {
            Some(chats) => Frame::Events(chats.iter().filter_map(|c| to_event(c, false)).collect()),
            None => Frame::Ignored,
        },
        Some(RECENT) => match root["bdy"]["messageList"].as_array() {
            Some(list) => Frame::Recent(ChatEvent::RecentChats {
                events: list.iter().filter_map(|c| to_event(c, true)).collect(),
                user_count: root["bdy"]["userCount"].as_u64().unwrap_or(0),
            }),
            None => Frame::Ignored,
        },
        _ => Frame::Ignored,
    })
}

/// `extras`, `profile`은 JSON 문자열. 깨져 있으면 `None`
fn embedded<T: serde::de::DeserializeOwned>(value: &Value) -> Option<T> {
    let inner: Value = serde_json::from_str(value.as_str()?).ok()?;
    if inner.is_null() { None } else { decode(inner).ok() }
}

/// 실시간 채팅과 최근 채팅은 필드 이름이 다름
fn to_event(chat: &Value, recent: bool) -> Option<ChatEvent> {
    let [user, content, type_code, time] = if recent {
        ["userId", "content", "messageTypeCode", "createTime"]
    } else {
        ["uid", "msg", "msgTypeCode", "ctime"]
    };
    let user_id = chat[user].as_str().unwrap_or_default();
    if user_id == "@OPEN" {
        return None;
    }
    let type_code = chat[type_code].as_i64().unwrap_or(TYPE_TEXT);
    let extras: Option<ChatExtras> = embedded(&chat["extras"]);
    let message = ChatMessage {
        user_id: user_id.into(),
        content: chat[content].as_str().unwrap_or_default().into(),
        created_at: DateTime::from_timestamp_millis(chat[time].as_i64().unwrap_or(0))
            .unwrap_or_default(),
        profile: embedded(&chat["profile"]),
        extras: extras.clone(),
        type_code,
        raw: chat.clone(),
    };
    let extras = extras.unwrap_or_default();
    Some(if type_code == TYPE_DONATION || extras.pay_amount > 0 {
        ChatEvent::Donation {
            message,
            amount: extras.pay_amount.max(0) as u64,
            donation_type: extras.donation_type,
        }
    } else if type_code == TYPE_SUBSCRIPTION {
        ChatEvent::Subscription { message, months: extras.month, tier_name: extras.tier_name }
    } else {
        ChatEvent::Message(message)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events(text: &str) -> Vec<ChatEvent> {
        match parse(text).unwrap() {
            Frame::Events(events) => events,
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn parses_chat_and_skips_system_messages() {
        let events = events(
            r#"{"cmd":93101,"bdy":[{"uid":"@OPEN","msg":"입장","msgTypeCode":1,"ctime":1},
            {"uid":"u1","msg":"안녕","msgTypeCode":1,"ctime":1700000000000,
             "extras":"{\"osType\":\"PC\",\"emojis\":\"\"}","profile":"{\"nickname\":\"nick\"}"}]}"#,
        );
        let [ChatEvent::Message(m)] = events.as_slice() else { panic!("{events:?}") };
        assert_eq!(m.content, "안녕");
        assert_eq!(m.nickname(), Some("nick"));
        assert_eq!(m.created_at.timestamp_millis(), 1_700_000_000_000);
    }

    #[test]
    fn parses_donation_subscription_and_broken_extras() {
        let donation = events(
            r#"{"cmd":93102,"bdy":[{"uid":"u","msg":"!","msgTypeCode":10,"ctime":1,
            "extras":"{\"payAmount\":\"1000\",\"donationType\":\"MISSION\",\"missionText\":null}"}]}"#,
        );
        assert!(
            matches!(&donation[0], ChatEvent::Donation { amount: 1000, donation_type: Some(t), .. } if t == "MISSION")
        );
        let sub = events(
            r#"{"cmd":93101,"bdy":[{"uid":"u","msgTypeCode":11,"extras":"{\"month\":3,\"tierName\":\"티어1\"}"}]}"#,
        );
        assert!(matches!(&sub[0], ChatEvent::Subscription { months: 3, .. }));
        let broken = events(r#"{"cmd":93101,"bdy":[{"uid":"u","msg":"hi","extras":"{broken"}]}"#);
        assert!(matches!(&broken[0], ChatEvent::Message(m) if m.extras.is_none()));
    }

    #[test]
    fn parses_handshake_and_recent_chats() {
        assert!(
            matches!(parse(r#"{"cmd":10100,"retCode":0,"bdy":{"sid":"s"}}"#), Ok(Frame::Connected(s)) if s == "s")
        );
        assert!(matches!(
            parse(r#"{"cmd":10100,"retCode":3,"retMsg":"no"}"#),
            Ok(Frame::Rejected(3, _))
        ));
        let text = r#"{"cmd":15101,"bdy":{"userCount":7,"messageList":[
            {"userId":"u1","content":"예전","messageTypeCode":1,"createTime":1}]}}"#;
        let Ok(Frame::Recent(ChatEvent::RecentChats { events, user_count: 7 })) = parse(text)
        else {
            panic!()
        };
        assert_eq!(events.len(), 1);
    }

    #[test]
    fn builds_chat_send_frame_with_extra_token() {
        let frame = send_frame("chat", "channel", "session", "extra", "hello", 123);
        let root: Value = serde_json::from_str(&frame).unwrap();
        let extras: Value = serde_json::from_str(root["bdy"]["extras"].as_str().unwrap()).unwrap();
        assert_eq!(extras["extraToken"], "extra");
        assert_eq!(extras["streamingChannelId"], "channel");
        assert!(extras["emojis"].is_object());
        assert!(!root["retry"].as_bool().unwrap());
    }

    #[test]
    fn server_number_matches_kotlin() {
        assert_eq!(server_number("abc"), 7);
        assert_eq!(server_number("a"), 8);
    }
}
