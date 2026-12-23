//! 공식 세션 이벤트 (Socket.IO v2 / Engine.IO 3).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use serde::Deserialize;
use serde_json::Value;
use streaming_core_rs::socket::{self, Actions, Options, Protocol};
use streaming_core_rs::{Connection, Error, Event, Result};
use tokio::time::Instant;

use crate::http::decode;
use crate::models::lenient;
use crate::{Chzzk, SessionEventType, SessionType};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionBadge {
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionProfile {
    pub nickname: String,
    pub badges: Vec<SessionBadge>,
    pub verified_mark: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionChat {
    pub channel_id: String,
    pub sender_channel_id: String,
    pub chat_channel_id: String,
    pub profile: Option<SessionProfile>,
    pub user_role_code: Option<String>,
    pub content: String,
    pub emojis: HashMap<String, String>,
    #[serde(deserialize_with = "lenient")]
    pub message_time: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionDonation {
    pub donation_type: Option<String>,
    pub channel_id: String,
    pub donator_channel_id: String,
    pub donator_nickname: String,
    #[serde(deserialize_with = "lenient")]
    pub pay_amount: u64,
    pub donation_text: String,
    pub emojis: HashMap<String, String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionSubscription {
    pub channel_id: String,
    pub subscriber_channel_id: String,
    pub subscriber_nickname: String,
    #[serde(deserialize_with = "lenient")]
    pub tier_no: u32,
    pub tier_name: String,
    #[serde(deserialize_with = "lenient")]
    pub month: u32,
}

#[derive(Debug, Clone)]
pub enum SessionEvent {
    Subscribed { event_type: Option<SessionEventType>, channel_id: Option<String> },
    Unsubscribed { event_type: Option<SessionEventType>, channel_id: Option<String> },
    Revoked { event_type: Option<SessionEventType>, channel_id: Option<String> },
    Chat(SessionChat),
    Donation(SessionDonation),
    Subscription(SessionSubscription),
}

#[derive(Debug, Default)]
struct Shared {
    session_key: Option<String>,
    subscriptions: HashSet<SessionEventType>,
}

fn lock(shared: &Mutex<Shared>) -> MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

struct SessionProtocol {
    chzzk: Chzzk,
    kind: SessionType,
    shared: Arc<Mutex<Shared>>,
    heartbeat: Option<Heartbeat>,
}

struct Heartbeat {
    every: Duration,
    limit: Duration,
    last_ping: Instant,
    last_pong: Instant,
}

impl Protocol for SessionProtocol {
    type Message = SessionEvent;
    type Command = std::convert::Infallible;

    async fn url(&mut self) -> Result<String> {
        let session_url = self.chzzk.sessions().create_url(self.kind).await?;
        socket_url(&session_url)
    }

    fn on_text(&mut self, text: &str, actions: &mut Actions<SessionEvent>) -> Result<()> {
        match parse(text)? {
            Packet::Open { interval, timeout } => {
                self.heartbeat = Some(Heartbeat {
                    every: interval,
                    limit: interval + timeout,
                    last_ping: Instant::now(),
                    last_pong: Instant::now(),
                });
            }
            Packet::Ping => actions.send.push("3".into()),
            Packet::Pong => {
                if let Some(h) = &mut self.heartbeat {
                    h.last_pong = Instant::now();
                }
            }
            Packet::Disconnected => actions.close = Some("disconnected by server".into()),
            Packet::Failed(message) => actions.close = Some(format!("session error: {message}")),
            Packet::Event(name, data) => self.handle_event(&name, data, actions)?,
            Packet::Ignored => {}
        }
        Ok(())
    }

    async fn on_ready(&mut self) -> Result<Vec<Error>> {
        let (key, events) = {
            let shared = lock(&self.shared);
            (shared.session_key.clone(), shared.subscriptions.iter().copied().collect::<Vec<_>>())
        };
        let Some(key) = key else { return Ok(Vec::new()) };
        let mut errors = Vec::new();
        for event in events {
            if let Err(error) = self.chzzk.sessions().subscribe(&key, event).await {
                errors.push(error);
            }
        }
        Ok(errors)
    }

    fn on_tick(&mut self, actions: &mut Actions<SessionEvent>) {
        let Some(h) = &mut self.heartbeat else { return };
        if h.last_pong.elapsed() > h.limit {
            actions.close = Some("ping timeout".into());
        } else if h.last_ping.elapsed() >= h.every {
            h.last_ping = Instant::now();
            actions.send.push("2".into());
        }
    }

    fn on_disconnect(&mut self, _actions: &mut Actions<SessionEvent>) {
        self.heartbeat = None;
        lock(&self.shared).session_key = None;
    }
}

impl SessionProtocol {
    fn handle_event(
        &mut self,
        name: &str,
        data: Value,
        actions: &mut Actions<SessionEvent>,
    ) -> Result<()> {
        match name {
            "CHAT" => actions.emit.push(SessionEvent::Chat(decode(data)?)),
            "DONATION" => actions.emit.push(SessionEvent::Donation(decode(data)?)),
            "SUBSCRIPTION" => actions.emit.push(SessionEvent::Subscription(decode(data)?)),
            "SYSTEM" => {
                let kind = data["type"].as_str().unwrap_or_default().to_ascii_lowercase();
                let body = &data["data"];
                let event_type: Option<SessionEventType> =
                    serde_json::from_value(body["eventType"].clone()).ok();
                let channel_id = body["channelId"].as_str().map(String::from);
                match kind.as_str() {
                    "connected" => {
                        let key = body["sessionKey"]
                            .as_str()
                            .ok_or_else(|| Error::Parse("the sessionKey is missing".into()))?;
                        lock(&self.shared).session_key = Some(key.into());
                        actions.ready = true;
                    }
                    "subscribed" => {
                        actions.emit.push(SessionEvent::Subscribed { event_type, channel_id });
                    }
                    "unsubscribed" => {
                        actions.emit.push(SessionEvent::Unsubscribed { event_type, channel_id });
                    }
                    "revoked" => {
                        if let Some(event) = event_type {
                            lock(&self.shared).subscriptions.remove(&event);
                        }
                        actions.emit.push(SessionEvent::Revoked { event_type, channel_id });
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// 세션 연결. 재연결 시 구독도 복구
#[derive(Debug)]
pub struct SessionConnection {
    inner: Connection<SessionEvent>,
    chzzk: Chzzk,
    shared: Arc<Mutex<Shared>>,
}

impl SessionConnection {
    pub async fn next(&mut self) -> Option<Event<SessionEvent>> {
        self.inner.next().await
    }

    pub fn session_key(&self) -> Option<String> {
        lock(&self.shared).session_key.clone()
    }

    pub async fn subscribe(&self, event: SessionEventType) -> Result<()> {
        let key = {
            let mut shared = lock(&self.shared);
            shared.subscriptions.insert(event);
            shared.session_key.clone()
        };
        match key {
            Some(key) => self.chzzk.sessions().subscribe(&key, event).await,
            None => Ok(()),
        }
    }

    pub async fn unsubscribe(&self, event: SessionEventType) -> Result<()> {
        let key = {
            let mut shared = lock(&self.shared);
            shared.subscriptions.remove(&event);
            shared.session_key.clone()
        };
        match key {
            Some(key) => self.chzzk.sessions().unsubscribe(&key, event).await,
            None => Ok(()),
        }
    }

    pub async fn close(self) {
        self.inner.close().await;
    }
}

impl Chzzk {
    pub async fn connect_session(
        &self,
        kind: SessionType,
        events: &[SessionEventType],
    ) -> Result<SessionConnection> {
        let shared = Arc::new(Mutex::new(Shared {
            session_key: None,
            subscriptions: events.iter().copied().collect(),
        }));
        let protocol =
            SessionProtocol { chzzk: self.clone(), kind, shared: shared.clone(), heartbeat: None };
        let inner = socket::connect(protocol, Options::default()).await?;
        Ok(SessionConnection { inner, chzzk: self.clone(), shared })
    }
}

fn socket_url(session_url: &str) -> Result<String> {
    let invalid = || Error::Parse("invalid session url".into());
    let mut url = url::Url::parse(session_url).map_err(|_| invalid())?;
    let scheme = if url.scheme() == "https" { "wss" } else { "ws" };
    url.set_scheme(scheme).map_err(|_| invalid())?;
    url.set_path("/socket.io/");
    url.query_pairs_mut().append_pair("EIO", "3").append_pair("transport", "websocket");
    Ok(url.into())
}

#[derive(Debug, PartialEq)]
enum Packet {
    Open { interval: Duration, timeout: Duration },
    Ping,
    Pong,
    Disconnected,
    Event(String, Value),
    Failed(String),
    Ignored,
}

fn parse(text: &str) -> Result<Packet> {
    let mut chars = text.chars();
    Ok(match chars.next() {
        Some('0') => {
            let open: Value = serde_json::from_str(chars.as_str()).unwrap_or_default();
            let millis =
                |key: &str, default| Duration::from_millis(open[key].as_u64().unwrap_or(default));
            Packet::Open {
                interval: millis("pingInterval", 25_000),
                timeout: millis("pingTimeout", 60_000),
            }
        }
        Some('1') => Packet::Disconnected,
        Some('2') => Packet::Ping,
        Some('3') => Packet::Pong,
        Some('4') => match chars.next() {
            Some('1') => Packet::Disconnected,
            Some('4') => Packet::Failed(chars.as_str().into()),
            Some('2') => {
                let body = chars.as_str();
                let Some(start) = body.find('[') else { return Ok(Packet::Ignored) };
                let arguments: Vec<Value> = serde_json::from_str(&body[start..])?;
                let mut arguments = arguments.into_iter();
                let Some(Value::String(name)) = arguments.next() else {
                    return Ok(Packet::Ignored);
                };
                let data = match arguments.next().unwrap_or_default() {
                    Value::String(s) => serde_json::from_str(&s).unwrap_or(Value::String(s)),
                    other => other,
                };
                Packet::Event(name, data)
            }
            _ => Packet::Ignored,
        },
        _ => Packet::Ignored,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_socket_url() {
        assert_eq!(
            socket_url("https://ssio08.nchat.naver.com:443?auth=TOKEN").unwrap(),
            "wss://ssio08.nchat.naver.com/socket.io/?auth=TOKEN&EIO=3&transport=websocket"
        );
    }

    #[test]
    fn parses_packets() {
        assert_eq!(
            parse(r#"0{"pingInterval":25000,"pingTimeout":5000}"#).unwrap(),
            Packet::Open { interval: Duration::from_secs(25), timeout: Duration::from_secs(5) }
        );
        assert_eq!(parse("41").unwrap(), Packet::Disconnected);
        let a = parse(r#"42["SYSTEM",{"type":"connected"}]"#).unwrap();
        let b = parse(r#"42["SYSTEM","{\"type\":\"connected\"}"]"#).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn reads_string_amounts() {
        let Packet::Event(_, data) =
            parse(r#"42["DONATION",{"payAmount":"1000","donationText":"응원","emojis":null}]"#)
                .unwrap()
        else {
            panic!()
        };
        let donation: SessionDonation = decode(data).unwrap();
        assert_eq!(donation.pay_amount, 1000);
    }
}
