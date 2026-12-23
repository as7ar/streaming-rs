#![doc = include_str!("../README.md")]

use std::time::Duration;

use chrono::{DateTime, Utc};
use serde_json::Value;
pub use streaming_core_rs::{Connection, Error, Event, Result};
use streaming_core_rs::{Context, Control};

const DEFAULT_BASE: &str = "https://www.googleapis.com/youtube/v3";

#[derive(Debug, Clone, PartialEq)]
pub struct Author {
    pub name: String,
    pub channel_id: String,
}

#[derive(Debug, Clone)]
pub struct Message {
    pub id: String,
    pub author: Author,
    pub published_at: Option<DateTime<Utc>>,
    pub video_id: String,
    pub raw: Value,
}

#[derive(Debug, Clone)]
pub enum YouTubeEvent {
    Chat { message: Message, text: String },
    SuperChat { message: Message, amount: String, comment: String },
    SuperSticker { message: Message, amount: String, sticker_id: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChannelInfo {
    pub channel_id: String,
    pub name: String,
    /// 구독자 수를 숨긴 채널은 `None`.
    pub subscriber_count: Option<u64>,
}

#[derive(Clone)]
pub struct YouTube {
    http: reqwest::Client,
    api_key: String,
    base: String,
}

impl std::fmt::Debug for YouTube {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("YouTube(api_key=***)")
    }
}

impl YouTube {
    pub fn new(api_key: impl Into<String>) -> Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(20))
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
            api_key: api_key.into(),
            base: DEFAULT_BASE.into(),
        })
    }

    #[doc(hidden)]
    pub fn base_url(mut self, base: impl Into<String>) -> Self {
        self.base = base.into();
        self
    }

    async fn get(&self, path: &str, query: &[(&str, &str)]) -> Result<Value> {
        // 키는 주소에 남지 않게 헤더로 전송
        let response = self
            .http
            .get(format!("{}/{path}", self.base))
            .header("X-goog-api-key", &self.api_key)
            .query(query)
            .send()
            .await?;
        let status = response.status().as_u16();
        let body: Value = response.json().await.unwrap_or_default();
        if (200..300).contains(&status) {
            return Ok(body);
        }
        let reason = body["error"]["errors"][0]["reason"].as_str().unwrap_or_default();
        let message = body["error"]["message"].as_str().unwrap_or_default();
        let message = format!("{reason} {message}");
        Err(match reason {
            "liveChatEnded" | "liveChatNotFound" | "liveChatDisabled" => Error::NotLive(message),
            "rateLimitExceeded" => Error::Api { status, code: None, message },
            "quotaExceeded" => Error::Rejected(message),
            _ if matches!(status, 400 | 401 | 403) => Error::Unauthorized { status, message },
            _ => Error::Api { status, code: None, message },
        })
    }

    async fn video(&self, video_id: &str, part: &str) -> Result<Value> {
        let mut body = self.get("videos", &[("part", part), ("id", video_id)]).await?;
        match body["items"][0].take() {
            Value::Null => Err(Error::NotFound(format!("video does not exist: {video_id}"))),
            video => Ok(video),
        }
    }

    pub async fn channel_info(&self, video_id: &str) -> Result<ChannelInfo> {
        let video = self.video(video_id, "snippet").await?;
        let id = video["snippet"]["channelId"].as_str().unwrap_or_default().to_owned();
        let body = self.get("channels", &[("part", "snippet,statistics"), ("id", &id)]).await?;
        let channel = &body["items"][0];
        let name = channel["snippet"]["title"]
            .as_str()
            .ok_or_else(|| Error::NotFound(format!("channel does not exist: {id}")))?;
        Ok(ChannelInfo {
            name: name.into(),
            subscriber_count: channel["statistics"]["subscriberCount"]
                .as_str()
                .and_then(|s| s.parse().ok()),
            channel_id: id,
        })
    }

    /// 연결한 뒤에 온 메시지 수신
    pub async fn connect(&self, video_id: impl Into<String>) -> Result<Connection<YouTubeEvent>> {
        self.connect_with(video_id, false).await
    }

    /// `include_history`가 `true`면 연결 전의 최근 메시지도 수신
    pub async fn connect_with(
        &self,
        video_id: impl Into<String>,
        include_history: bool,
    ) -> Result<Connection<YouTubeEvent>> {
        let (client, video_id) = (self.clone(), video_id.into());
        Connection::spawn(move |context| poll(client, video_id, include_history, context)).await
    }
}

async fn poll(
    client: YouTube,
    video_id: String,
    include_history: bool,
    mut context: Context<YouTubeEvent, std::convert::Infallible>,
) {
    let chat_id = match client.video(&video_id, "liveStreamingDetails").await {
        Ok(video) => video["liveStreamingDetails"]["activeLiveChatId"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| Error::NotLive("the video has no active live chat".into())),
        Err(error) => Err(error),
    };
    let chat_id = match chat_id {
        Ok(id) => id,
        Err(error) => return context.fail(error),
    };
    context.ready();
    context.emit(Event::Connected { reconnect: false });

    // 첫 응답은 연결 전의 기록. 로컬 시계와 비교하지 않음
    let mut skip = !include_history;
    let mut page_token = String::new();
    let mut backoff = Duration::from_secs(5);
    let reason = loop {
        let mut query = vec![("liveChatId", chat_id.as_str()), ("part", "snippet,authorDetails")];
        if !page_token.is_empty() {
            query.push(("pageToken", page_token.as_str()));
        }
        let wait = match client.get("liveChat/messages", &query).await {
            Ok(body) => {
                backoff = Duration::from_secs(5);
                for item in body["items"].as_array().into_iter().flatten() {
                    if !skip && let Some(event) = parse_message(item, &video_id) {
                        context.emit(Event::Message(event));
                    }
                }
                skip = false;
                if let Some(token) = body["nextPageToken"].as_str() {
                    page_token = token.into();
                }
                if body["offlineAt"].is_string() {
                    break "the broadcast ended".to_owned();
                }
                // API가 정한 간격 준수 (할당량 절약)
                Duration::from_millis(
                    body["pollingIntervalMillis"].as_u64().unwrap_or(5000).max(1000),
                )
            }
            Err(error) => {
                let stop = error.is_fatal() || matches!(error, Error::NotLive(_));
                let reason = error.to_string();
                context.emit(Event::Error(error));
                if stop {
                    break reason;
                }
                let wait = backoff;
                backoff = (backoff * 2).min(Duration::from_secs(60));
                wait
            }
        };
        tokio::select! {
            () = tokio::time::sleep(wait) => {}
            control = context.control.recv() => {
                if matches!(control, Some(Control::Close) | None) {
                    break "closed".to_owned();
                }
            }
        }
    };
    context.emit(Event::Disconnected { reason: Some(reason), will_reconnect: false });
}

fn parse_message(item: &Value, video_id: &str) -> Option<YouTubeEvent> {
    let snippet = &item["snippet"];
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let message = Message {
        id: text(&item["id"]),
        author: Author {
            name: text(&item["authorDetails"]["displayName"]),
            channel_id: text(&item["authorDetails"]["channelId"]),
        },
        published_at: snippet["publishedAt"].as_str().and_then(|s| s.parse().ok()),
        video_id: video_id.into(),
        raw: item.clone(),
    };
    match snippet["type"].as_str()? {
        "textMessageEvent" => {
            Some(YouTubeEvent::Chat { message, text: text(&snippet["displayMessage"]) })
        }
        "superChatEvent" => {
            let details = &snippet["superChatDetails"];
            Some(YouTubeEvent::SuperChat {
                message,
                amount: text(&details["amountDisplayString"]),
                comment: text(&details["userComment"]),
            })
        }
        "superStickerEvent" => {
            let details = &snippet["superStickerDetails"];
            Some(YouTubeEvent::SuperSticker {
                message,
                amount: text(&details["amountDisplayString"]),
                sticker_id: text(&details["superStickerMetadata"]["stickerId"]),
            })
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_super_chat_and_ignores_unknown_types() {
        let item = json!({ "id": "1", "snippet": { "type": "superChatEvent",
            "publishedAt": "2026-01-01T00:00:00.5+00:00",
            "superChatDetails": { "amountDisplayString": "₩1,000", "userComment": "hi" } },
            "authorDetails": { "displayName": "n" } });
        let Some(YouTubeEvent::SuperChat { message, .. }) = parse_message(&item, "v") else {
            panic!()
        };
        assert!(message.published_at.is_some());
        assert!(parse_message(&json!({ "snippet": { "type": "tombstone" } }), "v").is_none());
    }
}
