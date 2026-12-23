use std::time::Duration;

use serde_json::{Value, json};
use streaming_core_rs::socket::{self, Actions, Options, Protocol};
use tokio::time::Instant;

use crate::{Connection, Error, Helix, Result};

/// 구독할 이벤트. 괄호 안은 토큰에 필요한 권한
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubscriptionKind {
    /// 비트 (`bits:read`).
    Cheer,
    /// 새 구독 (`channel:read:subscriptions`). 재구독은 미포함
    Subscribe,
    /// 시청자가 채팅에 공유한 재구독 (`channel:read:subscriptions`).
    Resubscribe,
    /// 선물 구독 (`channel:read:subscriptions`).
    Gift,
    /// 채널 포인트 사용 (`channel:read:redemptions`).
    Redemption,
}

impl SubscriptionKind {
    fn name(self) -> &'static str {
        match self {
            Self::Cheer => "channel.cheer",
            Self::Subscribe => "channel.subscribe",
            Self::Resubscribe => "channel.subscription.message",
            Self::Gift => "channel.subscription.gift",
            Self::Redemption => "channel.channel_points_custom_reward_redemption.add",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TwitchEvent {
    Cheer {
        /// 익명이면 `None`.
        user_id: Option<String>,
        user_name: Option<String>,
        bits: u64,
        message: String,
    },
    Subscribe {
        user_id: String,
        user_name: String,
        tier: String,
        is_gift: bool,
    },
    Resubscribe {
        user_id: String,
        user_name: String,
        tier: String,
        cumulative_months: u64,
        /// 연속 구독을 공개하지 않으면 `None`.
        streak_months: Option<u64>,
        message: String,
    },
    Gift {
        /// 익명 선물이면 `None`.
        user_id: Option<String>,
        user_name: Option<String>,
        tier: String,
        total: u64,
    },
    Redemption {
        id: String,
        user_id: String,
        user_name: String,
        reward_id: String,
        reward_title: String,
        cost: u64,
        input: String,
        status: String,
    },
}

pub struct TwitchEvents;

impl TwitchEvents {
    pub async fn connect(
        helix: Helix,
        broadcaster_id: impl Into<String>,
        kinds: &[SubscriptionKind],
    ) -> Result<Connection<TwitchEvent>> {
        if kinds.is_empty() {
            return Err(Error::InvalidArgument("choose at least one event".into()));
        }
        let protocol = EventSub {
            helix,
            broadcaster_id: broadcaster_id.into(),
            kinds: kinds.to_vec(),
            session_id: None,
            reconnect_url: None,
            connecting_to_reconnect: false,
            migrated_session: false,
            silence_limit: Duration::from_secs(60),
            last_message: Instant::now(),
        };
        socket::connect(protocol, Options::default()).await
    }
}

struct EventSub {
    helix: Helix,
    broadcaster_id: String,
    kinds: Vec<SubscriptionKind>,
    session_id: Option<String>,
    reconnect_url: Option<String>,
    connecting_to_reconnect: bool,
    migrated_session: bool,
    silence_limit: Duration,
    last_message: Instant,
}

impl Protocol for EventSub {
    type Message = TwitchEvent;
    type Command = std::convert::Infallible;

    async fn url(&mut self) -> Result<String> {
        self.last_message = Instant::now();
        Ok("wss://eventsub.wss.twitch.tv/ws".into())
    }

    fn take_reconnect_url(&mut self) -> Option<String> {
        let url = self.reconnect_url.take();
        self.connecting_to_reconnect = url.is_some();
        url
    }

    fn reconnect_complete(&self) -> bool {
        self.migrated_session
    }

    fn on_text(&mut self, text: &str, actions: &mut Actions<TwitchEvent>) -> Result<()> {
        self.last_message = Instant::now();
        let json: Value = serde_json::from_str(text)?;
        let payload = &json["payload"];
        match json["metadata"]["message_type"].as_str().unwrap_or_default() {
            "session_welcome" => {
                let session = &payload["session"];
                self.session_id = session["id"].as_str().map(String::from);
                self.migrated_session = self.connecting_to_reconnect;
                self.connecting_to_reconnect = false;
                if let Some(seconds) = session["keepalive_timeout_seconds"].as_u64() {
                    self.silence_limit = Duration::from_secs(seconds + 10);
                }
                actions.ready = true;
            }
            "session_reconnect" => {
                self.reconnect_url = payload["session"]["reconnect_url"].as_str().map(String::from);
                if self.reconnect_url.is_none() {
                    actions.close = Some("server sent an invalid reconnect message".into());
                }
            }
            "revocation" => actions.errors.push(Error::Unavailable(format!(
                "subscription revoked: {} ({})",
                payload["subscription"]["type"], payload["subscription"]["status"]
            ))),
            "notification" => {
                let kind = payload["subscription"]["type"].as_str().unwrap_or_default();
                actions.emit.extend(parse_event(kind, &payload["event"]));
            }
            _ => {}
        }
        Ok(())
    }

    async fn on_ready(&mut self) -> Result<Vec<Error>> {
        if self.migrated_session {
            self.migrated_session = false;
            return Ok(Vec::new());
        }
        let session_id = self.session_id.clone().unwrap_or_default();
        let mut errors = Vec::new();
        for kind in &self.kinds {
            let body = json!({
                "type": kind.name(),
                "version": "1",
                "condition": { "broadcaster_user_id": self.broadcaster_id },
                "transport": { "method": "websocket", "session_id": session_id },
            });
            if let Err(error) = self.helix.post("eventsub/subscriptions", &body).await {
                errors.push(error);
            }
        }
        // 하나도 구독하지 못하면 연결 실패 처리
        if errors.len() == self.kinds.len() {
            return Err(errors.remove(0));
        }
        Ok(errors)
    }

    fn on_disconnect(&mut self, _actions: &mut Actions<TwitchEvent>) {
        self.session_id = None;
        self.migrated_session = false;
        self.connecting_to_reconnect = false;
    }

    fn on_tick(&mut self, actions: &mut Actions<TwitchEvent>) {
        if self.last_message.elapsed() > self.silence_limit {
            actions.close = Some("keepalive timeout".into());
        }
    }
}

fn parse_event(kind: &str, event: &Value) -> Option<TwitchEvent> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let user_id = text(&event["user_id"]);
    let user_name = text(&event["user_name"]);
    Some(match kind {
        "channel.cheer" => TwitchEvent::Cheer {
            user_id: event["user_id"].as_str().map(String::from),
            user_name: event["user_name"].as_str().map(String::from),
            bits: event["bits"].as_u64()?,
            message: text(&event["message"]),
        },
        "channel.subscribe" => TwitchEvent::Subscribe {
            user_id,
            user_name,
            tier: text(&event["tier"]),
            is_gift: event["is_gift"].as_bool().unwrap_or(false),
        },
        "channel.subscription.message" => TwitchEvent::Resubscribe {
            user_id,
            user_name,
            tier: text(&event["tier"]),
            cumulative_months: event["cumulative_months"].as_u64()?,
            streak_months: event["streak_months"].as_u64(),
            message: text(&event["message"]["text"]),
        },
        "channel.subscription.gift" => TwitchEvent::Gift {
            user_id: event["user_id"].as_str().map(String::from),
            user_name: event["user_name"].as_str().map(String::from),
            tier: text(&event["tier"]),
            total: event["total"].as_u64()?,
        },
        "channel.channel_points_custom_reward_redemption.add" => TwitchEvent::Redemption {
            id: text(&event["id"]),
            user_id,
            user_name,
            reward_id: text(&event["reward"]["id"]),
            reward_title: text(&event["reward"]["title"]),
            cost: event["reward"]["cost"].as_u64().unwrap_or(0),
            input: text(&event["user_input"]),
            status: text(&event["status"]),
        },
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrates_eventsub_session_without_resubscribing() {
        let mut protocol = EventSub {
            helix: Helix::new("client", "token").unwrap(),
            broadcaster_id: "123".into(),
            kinds: vec![SubscriptionKind::Cheer],
            session_id: Some("old".into()),
            reconnect_url: None,
            connecting_to_reconnect: false,
            migrated_session: false,
            silence_limit: Duration::from_secs(60),
            last_message: Instant::now(),
        };
        let mut actions = Actions::default();
        protocol.on_text(
            r#"{"metadata":{"message_type":"session_reconnect"},"payload":{"session":{"reconnect_url":"wss://new.example/ws"}}}"#,
            &mut actions,
        ).unwrap();
        assert!(actions.close.is_none());
        assert_eq!(
            protocol.take_reconnect_url().as_deref(),
            Some("wss://new.example/ws")
        );
        protocol.on_text(
            r#"{"metadata":{"message_type":"session_welcome"},"payload":{"session":{"id":"new","keepalive_timeout_seconds":10}}}"#,
            &mut actions,
        ).unwrap();
        assert!(protocol.reconnect_complete());
        assert_eq!(protocol.session_id.as_deref(), Some("new"));
        assert!(protocol.on_ready().await.unwrap().is_empty());
        assert!(!protocol.migrated_session);
    }

    #[tokio::test]
    async fn resets_to_fresh_session_after_migration_failure() {
        let mut protocol = EventSub {
            helix: Helix::new("client", "token").unwrap(),
            broadcaster_id: "123".into(),
            kinds: vec![SubscriptionKind::Cheer],
            session_id: Some("old".into()),
            reconnect_url: Some("wss://expired.example/ws".into()),
            connecting_to_reconnect: false,
            migrated_session: false,
            silence_limit: Duration::from_secs(60),
            last_message: Instant::now(),
        };
        assert_eq!(
            protocol.take_reconnect_url().as_deref(),
            Some("wss://expired.example/ws")
        );
        protocol.on_disconnect(&mut Actions::default());
        assert_eq!(protocol.url().await.unwrap(), "wss://eventsub.wss.twitch.tv/ws");
    }

    #[test]
    fn parses_notifications() {
        let event = json!({ "user_id": null, "user_name": null, "bits": 100, "message": "gg" });
        assert!(matches!(
            parse_event("channel.cheer", &event),
            Some(TwitchEvent::Cheer { user_id: None, bits: 100, .. })
        ));
        assert!(parse_event("channel.unknown", &event).is_none());

        let resub = json!({ "user_id": "1", "user_name": "n", "tier": "1000",
            "cumulative_months": 13, "streak_months": null, "message": { "text": "hi" } });
        assert!(matches!(
            parse_event("channel.subscription.message", &resub),
            Some(TwitchEvent::Resubscribe { cumulative_months: 13, streak_months: None, .. })
        ));
        let gift = json!({ "user_id": null, "tier": "1000", "total": 5 });
        assert!(matches!(
            parse_event("channel.subscription.gift", &gift),
            Some(TwitchEvent::Gift { user_id: None, total: 5, .. })
        ));
    }
}
