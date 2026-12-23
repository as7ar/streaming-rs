#![doc = include_str!("../README.md")]

use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use std::{convert::Infallible, time::Duration};
pub use streaming_core_rs::{Connection, Error, Event, Result};
use streaming_core_rs::{Context, Control};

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
    Membership { message: Message, text: String },
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChannelInfo {
    pub channel_id: String,
    pub name: String,
    /// 숨긴 경우 None. 공개 수치는 반올림될 수 있음.
    pub subscriber_count: Option<u64>,
}

#[derive(Debug, Clone)]
pub struct YouTube {
    http: reqwest::Client,
    base: String,
}

impl YouTube {
    /// 공개 라이브 채팅을 사용하며 API 키는 필요 없음.
    pub fn new() -> Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(20))
                .user_agent("Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36")
                .build()?,
            base: "https://www.youtube.com".into(),
        })
    }

    #[doc(hidden)]
    pub fn base_url(mut self, base: impl Into<String>) -> Self {
        self.base = base.into();
        self
    }

    async fn watch(&self, video_id: &str) -> Result<String> {
        let response = self
            .http
            .get(format!("{}/watch", self.base))
            .query(&[("v", video_id), ("hl", "en")])
            .send()
            .await?;
        let status = response.status().as_u16();
        if status != 200 {
            return Err(Error::Api {
                status,
                code: None,
                message: "watch page request failed".into(),
            });
        }
        Ok(response.text().await?)
    }

    pub async fn channel_info(&self, video_id: &str) -> Result<ChannelInfo> {
        let page = self.watch(video_id).await?;
        let player = extract_json(&page, "ytInitialPlayerResponse")
            .ok_or_else(|| Error::Parse("missing player response".into()))?;
        let details = &player["videoDetails"];
        let channel_id = details["channelId"]
            .as_str()
            .ok_or_else(|| Error::NotFound(format!("video does not exist: {video_id}")))?;
        let initial = extract_json(&page, "ytInitialData").unwrap_or(Value::Null);
        let count = find_key(&initial, "videoOwnerRenderer")
            .and_then(|v| v.get("subscriberCountText"))
            .map(runs_text)
            .and_then(|s| subscriber_count(&s));
        Ok(ChannelInfo {
            channel_id: channel_id.into(),
            name: details["author"].as_str().unwrap_or_default().into(),
            subscriber_count: count,
        })
    }

    /// 연결 이후 메시지 수신.
    pub async fn connect(&self, video_id: impl Into<String>) -> Result<Connection<YouTubeEvent>> {
        self.connect_with(video_id, false).await
    }

    /// include_history가 true면 첫 응답에 포함된 메시지도 수신.
    pub async fn connect_with(
        &self,
        video_id: impl Into<String>,
        include_history: bool,
    ) -> Result<Connection<YouTubeEvent>> {
        let (client, video_id) = (self.clone(), video_id.into());
        Connection::spawn(move |context| poll(client, video_id, include_history, context)).await
    }
}

// JSON 문자열 내부의 중괄호와 이스케이프는 serde가 처리하도록 함.
fn extract_json(page: &str, name: &str) -> Option<Value> {
    for marker in [format!("{name} ="), format!("{name}="), format!("\"{name}\":"), name.to_owned()]
    {
        for (i, _) in page.match_indices(&marker) {
            let rest = page[i + marker.len()..].trim_start();
            if let Some(Ok(value)) =
                serde_json::Deserializer::from_str(rest).into_iter::<Value>().next()
            {
                return Some(value);
            }
        }
    }
    None
}

fn find_key<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    if let Some(found) = value.get(key) {
        return Some(found);
    }
    match value {
        Value::Object(map) => map.values().find_map(|v| find_key(v, key)),
        Value::Array(items) => items.iter().find_map(|v| find_key(v, key)),
        _ => None,
    }
}

fn runs_text(value: &Value) -> String {
    if let Some(s) = value["simpleText"].as_str() {
        return s.into();
    }
    value["runs"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|r| {
            r["text"].as_str().or_else(|| r["emoji"]["shortcuts"][0].as_str()).unwrap_or_default()
        })
        .collect()
}

fn subscriber_count(s: &str) -> Option<u64> {
    let n = s.split_whitespace().next()?.replace(',', "");
    let (num, multiplier) = match n.chars().last()? {
        'K' => (&n[..n.len() - 1], 1_000.0),
        'M' => (&n[..n.len() - 1], 1_000_000.0),
        'B' => (&n[..n.len() - 1], 1_000_000_000.0),
        _ => (n.as_str(), 1.0),
    };
    num.parse::<f64>().ok().map(|v| (v * multiplier) as u64)
}

fn continuation(renderer: &Value) -> Option<(String, Duration)> {
    for item in renderer["continuations"].as_array()? {
        for key in
            ["timedContinuationData", "invalidationContinuationData", "reloadContinuationData"]
        {
            let data = &item[key];
            if let Some(token) = data["continuation"].as_str() {
                return Some((
                    token.into(),
                    Duration::from_millis(data["timeoutMs"].as_u64().unwrap_or(5000).max(1000)),
                ));
            }
        }
    }
    None
}

struct Session {
    key: String,
    client_version: String,
    client_name: String,
    token: String,
}

fn session(page: &str) -> Result<Session> {
    let initial = extract_json(page, "ytInitialData")
        .ok_or_else(|| Error::Parse("missing initial data".into()))?;
    let renderer = find_key(&initial, "liveChatRenderer")
        .ok_or_else(|| Error::NotLive("live chat is unavailable".into()))?;
    let (token, _) = continuation(renderer)
        .ok_or_else(|| Error::NotLive("live chat continuation is unavailable".into()))?;
    let config = extract_json(page, "ytcfg.set(")
        .ok_or_else(|| Error::Parse("missing YouTube configuration".into()))?;
    let key = config["INNERTUBE_API_KEY"]
        .as_str()
        .ok_or_else(|| Error::Parse("missing InnerTube key".into()))?;
    let version = config["INNERTUBE_CONTEXT"]["client"]["clientVersion"]
        .as_str()
        .or_else(|| config["INNERTUBE_CLIENT_VERSION"].as_str())
        .ok_or_else(|| Error::Parse("missing InnerTube client version".into()))?;
    Ok(Session {
        key: key.into(),
        client_version: version.into(),
        client_name: config["INNERTUBE_CONTEXT_CLIENT_NAME"].as_u64().unwrap_or(1).to_string(),
        token,
    })
}

async fn poll(
    client: YouTube,
    video_id: String,
    include_history: bool,
    mut context: Context<YouTubeEvent, Infallible>,
) {
    let page = match client.watch(&video_id).await {
        Ok(page) => page,
        Err(e) => return context.fail(e),
    };
    let mut session = match session(&page) {
        Ok(session) => session,
        Err(e) => return context.fail(e),
    };
    let mut first = true;
    let mut backoff = Duration::from_secs(5);
    loop {
        let response = client.http.post(format!("{}/youtubei/v1/live_chat/get_live_chat", client.base))
            .query(&[("key", &session.key)])
            .header("X-YouTube-Client-Name", &session.client_name)
            .header("X-YouTube-Client-Version", &session.client_version)
            .json(&json!({
                "context": { "client": { "clientName": "WEB", "clientVersion": session.client_version, "hl": "en" } },
                "continuation": session.token
            })).send().await;
        let result: Result<Value> = match response {
            Ok(response) if response.status().is_success() => {
                response.json().await.map_err(Into::into)
            }
            Ok(response) => Err(Error::Api {
                status: response.status().as_u16(),
                code: None,
                message: "live chat request failed".into(),
            }),
            Err(e) => Err(e.into()),
        };
        let wait = match result {
            Ok(body) => {
                let Some(renderer) = find_key(&body, "liveChatContinuation") else {
                    let error = Error::Parse("missing live chat continuation".into());
                    if first {
                        return context.fail(error);
                    }
                    context.emit(Event::Error(error));
                    break;
                };
                if first {
                    context.ready();
                    context.emit(Event::Connected { reconnect: false });
                }
                if !first || include_history {
                    for action in renderer["actions"].as_array().into_iter().flatten() {
                        for key in ["addChatItemAction", "replaceChatItemAction"] {
                            if let Some(event) = parse_message(&action[key]["item"], &video_id) {
                                context.emit(Event::Message(event));
                            }
                        }
                    }
                }
                first = false;
                backoff = Duration::from_secs(5);
                let Some((token, wait)) = continuation(renderer) else { break };
                session.token = token;
                wait
            }
            Err(error) => {
                if first {
                    return context.fail(error);
                }
                let fatal = matches!(&error, Error::Api { status: 400 | 401 | 403 | 404, .. });
                context.emit(Event::Error(error));
                if fatal {
                    break;
                }
                let wait = backoff;
                backoff = (backoff * 2).min(Duration::from_secs(60));
                wait
            }
        };
        tokio::select! {
            () = tokio::time::sleep(wait) => {}
            control = context.control.recv() => {
                if matches!(control, Some(Control::Close) | None) { break; }
            }
        }
    }
    context.emit(Event::Disconnected {
        reason: Some("closed or broadcast ended".into()),
        will_reconnect: false,
    });
}

fn parse_message(item: &Value, video_id: &str) -> Option<YouTubeEvent> {
    let (kind, data) = [
        "liveChatTextMessageRenderer",
        "liveChatPaidMessageRenderer",
        "liveChatPaidStickerRenderer",
        "liveChatMembershipItemRenderer",
    ]
    .into_iter()
    .find_map(|key| item.get(key).map(|v| (key, v)))?;
    let text = |key: &str| data[key].as_str().unwrap_or_default().to_owned();
    let message = Message {
        id: text("id"),
        author: Author {
            name: runs_text(&data["authorName"]),
            channel_id: text("authorExternalChannelId"),
        },
        published_at: data["timestampUsec"]
            .as_str()
            .and_then(|s| s.parse::<i64>().ok())
            .and_then(DateTime::<Utc>::from_timestamp_micros),
        video_id: video_id.into(),
        raw: item.clone(),
    };
    let content = runs_text(&data["message"]);
    Some(match kind {
        "liveChatTextMessageRenderer" => YouTubeEvent::Chat { message, text: content },
        "liveChatPaidMessageRenderer" => YouTubeEvent::SuperChat {
            message,
            amount: runs_text(&data["purchaseAmountText"]),
            comment: content,
        },
        "liveChatPaidStickerRenderer" => YouTubeEvent::SuperSticker {
            message,
            amount: runs_text(&data["purchaseAmountText"]),
            sticker_id: data["sticker"]["accessibility"]["accessibilityData"]["label"]
                .as_str()
                .unwrap_or_default()
                .into(),
        },
        _ => YouTubeEvent::Membership { message, text: runs_text(&data["headerSubtext"]) },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_config_and_initial_data() {
        let page = r#"ytcfg.set({"INNERTUBE_API_KEY":"key","INNERTUBE_CONTEXT":{"client":{"clientVersion":"1"}}}); ytInitialData = {"liveChatRenderer":{"continuations":[{"timedContinuationData":{"continuation":"token","timeoutMs":1200}}]}};"#;
        let s = session(page).unwrap();
        assert_eq!(s.key, "key");
        assert_eq!(s.token, "token");
        assert!(session("ytInitialData = {}").is_err());
    }

    #[test]
    fn parses_chat_and_super_chat() {
        let item = json!({"liveChatTextMessageRenderer": {
            "id":"1", "authorName":{"simpleText":"name"}, "authorExternalChannelId":"channel",
            "timestampUsec":"1767225600000000", "message":{"runs":[{"text":"hi "},{"emoji":{"shortcuts":[":wave:"]}}]}
        }});
        let Some(YouTubeEvent::Chat { message, text }) = parse_message(&item, "v") else {
            panic!()
        };
        assert_eq!(text, "hi :wave:");
        assert_eq!(message.author.channel_id, "channel");
        assert!(message.published_at.is_some());
        let paid = json!({"liveChatPaidMessageRenderer":{"purchaseAmountText":{"simpleText":"₩1,000"},"message":{"runs":[{"text":"hello"}]}}});
        assert!(
            matches!(parse_message(&paid, "v"), Some(YouTubeEvent::SuperChat { amount, comment, .. }) if amount == "₩1,000" && comment == "hello")
        );
        assert!(parse_message(&json!({"unknown":{}}), "v").is_none());
    }

    #[test]
    fn parses_subscriber_count() {
        assert_eq!(subscriber_count("1.25M subscribers"), Some(1_250_000));
        assert_eq!(subscriber_count("No subscribers"), None);
    }
}
