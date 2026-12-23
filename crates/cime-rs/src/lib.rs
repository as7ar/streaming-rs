#![doc = include_str!("../README.md")]

use std::convert::Infallible;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};
use streaming_core_rs::socket::{self, Actions, Options, Protocol};
pub use streaming_core_rs::{Connection, Error, Event, Result};

const BASE: &str = "https://ci.me/api/openapi";

#[derive(Clone, PartialEq)]
pub struct Tokens {
    pub access: String,
    pub refresh: String,
}

impl fmt::Debug for Tokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Tokens { .. }")
    }
}

type TokenCallback = Arc<dyn Fn(&Tokens) + Send + Sync>;

#[derive(Debug, Clone, PartialEq)]
pub enum CimeEvent {
    Chat {
        channel_id: String,
        sender_id: String,
        nickname: String,
        message: String,
        time: String,
    },
    Donation {
        channel_id: String,
        sender_id: String,
        nickname: String,
        donation_type: String,
        amount: i64,
        message: String,
    },
    Subscription {
        channel_id: String,
        sender_id: String,
        nickname: String,
        month: i64,
        tier: i64,
        tier_name: String,
        message: String,
    },
    /// 드롭스 추첨 결과. 채팅 구독에 포함
    Drops {
        channel_id: String,
        campaign_id: String,
        reward_id: String,
        reward_title: String,
        count: i64,
    },
    /// 굿즈 구매. 채팅 구독에 포함. 익명이면 `sender_id`, `nickname`이 빈 문자열
    GoodsPurchase {
        channel_id: String,
        sender_id: String,
        nickname: String,
        message: String,
        shop_name: String,
        item_name: String,
        item_count: i64,
        total_amount: Option<i64>,
        currency: String,
    },
    TokensRefreshed(Tokens),
}

#[derive(Clone)]
pub struct Builder {
    tokens: Tokens,
    credentials: Option<(String, String)>,
    kinds: Vec<String>,
    base: String,
    options: Options,
    on_tokens: Option<TokenCallback>,
}

impl Builder {
    pub fn credentials(
        mut self,
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> Self {
        self.credentials = Some((client_id.into(), client_secret.into()));
        self
    }

    /// 토큰 갱신 직후 호출. 이전 리프레시 토큰은 바로 무효가 되므로 새 값 저장 필요
    pub fn on_tokens(mut self, callback: impl Fn(&Tokens) + Send + Sync + 'static) -> Self {
        self.on_tokens = Some(Arc::new(callback));
        self
    }

    /// `chat`, `donation`, `subscription`
    pub fn events(mut self, kinds: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.kinds = kinds.into_iter().map(Into::into).collect();
        self
    }

    pub fn auto_reconnect(mut self, enabled: bool) -> Self {
        self.options.auto_reconnect = enabled;
        self
    }

    pub async fn connect(self) -> Result<Connection<CimeEvent>> {
        let client = reqwest::Client::builder().timeout(Duration::from_secs(20)).build()?;
        let protocol = CimeProtocol {
            client,
            tokens: self.tokens,
            credentials: self.credentials,
            kinds: self.kinds,
            base: self.base,
            on_tokens: self.on_tokens,
            session_key: String::new(),
            refreshed: false,
            last_ping: tokio::time::Instant::now(),
        };
        socket::connect(protocol, self.options).await
    }
}

pub struct Cime;

impl Cime {
    pub fn builder(access_token: impl Into<String>, refresh_token: impl Into<String>) -> Builder {
        Builder {
            tokens: Tokens { access: access_token.into(), refresh: refresh_token.into() },
            credentials: None,
            kinds: vec!["chat".into(), "donation".into(), "subscription".into()],
            base: BASE.into(),
            options: Options::default(),
            on_tokens: None,
        }
    }
}

struct CimeProtocol {
    client: reqwest::Client,
    tokens: Tokens,
    credentials: Option<(String, String)>,
    kinds: Vec<String>,
    base: String,
    session_key: String,
    refreshed: bool,
    last_ping: tokio::time::Instant,
    on_tokens: Option<TokenCallback>,
}

fn text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn number(value: &Value) -> i64 {
    value.as_i64().or_else(|| value.as_str().and_then(|s| s.parse().ok())).unwrap_or(0)
}

async fn json_response(response: reqwest::Response) -> Result<Value> {
    let status = response.status();
    let body = response.text().await?;
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(Error::Unauthorized { status: status.as_u16(), message: body });
    }
    if !status.is_success() {
        return Err(Error::Api { status: status.as_u16(), code: None, message: body });
    }
    if body.is_empty() {
        return Ok(Value::Null);
    }
    Ok(serde_json::from_str(&body)?)
}

impl CimeProtocol {
    async fn refresh(&mut self) -> Result<()> {
        let Some((id, secret)) = &self.credentials else {
            return Err(Error::MissingAuth(
                "CIME client credentials are required to refresh tokens".into(),
            ));
        };
        if self.tokens.refresh.is_empty() {
            return Err(Error::MissingAuth("CIME refresh token is missing".into()));
        }
        let response = self
            .client
            .post(format!("{}/auth/v1/token", self.base))
            .json(&json!({
                "grantType": "refresh_token", "clientId": id,
                "clientSecret": secret, "refreshToken": self.tokens.refresh
            }))
            .send()
            .await?;
        // 만료, 재사용된 리프레시 토큰은 다시 시도해도 실패
        if response.status() == reqwest::StatusCode::BAD_REQUEST {
            let message = response.text().await?;
            return Err(Error::Unauthorized { status: 400, message });
        }
        let body = json_response(response).await?;
        let access = text(&body["content"]["accessToken"]);
        let refresh = text(&body["content"]["refreshToken"]);
        if access.is_empty() || refresh.is_empty() {
            return Err(Error::Parse("CIME token response is incomplete".into()));
        }
        self.tokens = Tokens { access, refresh };
        self.refreshed = true;
        if let Some(callback) = &self.on_tokens {
            callback(&self.tokens);
        }
        Ok(())
    }

    fn emit_tokens(&mut self, actions: &mut Actions<CimeEvent>) {
        if std::mem::take(&mut self.refreshed) {
            actions.emit.push(CimeEvent::TokensRefreshed(self.tokens.clone()));
        }
    }
}

impl Protocol for CimeProtocol {
    type Message = CimeEvent;
    type Command = Infallible;

    async fn url(&mut self) -> Result<String> {
        let endpoint = format!("{}/open/v1/sessions/auth", self.base);
        let response = self.client.get(&endpoint).bearer_auth(&self.tokens.access).send().await?;
        let response = if response.status() == reqwest::StatusCode::UNAUTHORIZED {
            self.refresh().await?;
            self.client.get(&endpoint).bearer_auth(&self.tokens.access).send().await?
        } else {
            response
        };
        let body = json_response(response).await?;
        let url = text(&body["content"]["url"]);
        let parsed = url::Url::parse(&url).map_err(|e| Error::Parse(e.to_string()))?;
        self.session_key = parsed
            .query_pairs()
            .find(|(k, _)| k == "sessionKey")
            .map(|(_, v)| v.into_owned())
            .ok_or_else(|| Error::Parse("CIME session key missing".into()))?;
        Ok(url)
    }

    fn on_open(&mut self, actions: &mut Actions<CimeEvent>) {
        self.last_ping = tokio::time::Instant::now();
        self.emit_tokens(actions);
        actions.ready = true;
    }

    async fn on_ready(&mut self) -> Result<Vec<Error>> {
        let mut errors = Vec::new();
        let mut accepted = 0;
        for kind in &self.kinds {
            let response = self
                .client
                .post(format!(
                    "{}/open/v1/sessions/events/subscribe/{}",
                    self.base,
                    kind.to_ascii_lowercase()
                ))
                .query(&[("sessionKey", &self.session_key)])
                .bearer_auth(&self.tokens.access)
                .send()
                .await?;
            match json_response(response).await {
                Ok(_) => accepted += 1,
                // 권한이 없는 종류만 건너뜀
                Err(Error::Api { status: 403, message, .. }) => {
                    errors.push(Error::Api { status: 403, code: None, message });
                }
                Err(error) => return Err(error),
            }
        }
        if accepted == 0 {
            return Err(Error::Rejected("No CIME event subscriptions were accepted".into()));
        }
        Ok(errors)
    }

    fn on_text(&mut self, raw: &str, actions: &mut Actions<CimeEvent>) -> Result<()> {
        let body: Value = serde_json::from_str(raw)?;
        let data = &body["data"];
        let channel_id = text(&data["channelId"]);
        let event = match body["event"].as_str() {
            Some("CHAT") => CimeEvent::Chat {
                channel_id,
                sender_id: text(&data["senderChannelId"]),
                nickname: text(&data["profile"]["nickname"]),
                message: text(&data["content"]),
                time: text(&data["messageTime"]),
            },
            Some("DONATION") => CimeEvent::Donation {
                channel_id,
                sender_id: text(&data["donatorChannelId"]),
                nickname: text(&data["donatorNickname"]),
                donation_type: text(&data["donationType"]),
                amount: number(&data["payAmountNumber"]),
                message: text(&data["donationText"]),
            },
            Some("SUBSCRIPTION") => CimeEvent::Subscription {
                channel_id,
                sender_id: text(&data["subscriberChannelId"]),
                nickname: text(&data["subscriberChannelName"]),
                month: number(&data["month"]),
                tier: number(&data["tierNo"]),
                tier_name: text(&data["tierName"]),
                message: text(&data["subscriptionText"]),
            },
            Some("DROPS") => CimeEvent::Drops {
                channel_id,
                campaign_id: text(&data["campaignId"]),
                reward_id: text(&data["rewardId"]),
                reward_title: text(&data["rewardTitle"]),
                count: number(&data["count"]),
            },
            Some("GOODS_PURCHASE") => CimeEvent::GoodsPurchase {
                channel_id,
                sender_id: text(&data["senderChannelId"]),
                nickname: text(&data["profile"]["nickname"]),
                message: text(&data["content"]),
                shop_name: text(&data["shopName"]),
                item_name: text(&data["representativeItemName"]),
                item_count: number(&data["itemCount"]),
                total_amount: data["totalAmount"].as_i64(),
                currency: text(&data["currency"]),
            },
            _ => return Ok(()),
        };
        actions.emit.push(event);
        Ok(())
    }

    fn on_disconnect(&mut self, actions: &mut Actions<CimeEvent>) {
        self.emit_tokens(actions);
    }

    fn on_tick(&mut self, actions: &mut Actions<CimeEvent>) {
        if self.last_ping.elapsed() >= Duration::from_secs(60) {
            self.last_ping = tokio::time::Instant::now();
            actions.send.push(r#"{"type":"PING"}"#.into());
        }
    }

    fn keepalive(&self) -> Option<Duration> {
        Some(Duration::from_secs(60))
    }
}

#[cfg(test)]
mod tests {
    use futures_util::{SinkExt, StreamExt};
    use tokio::net::TcpListener;
    use tokio_tungstenite::{accept_async, tungstenite::Message};
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    async fn socket_url() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("ws://{}/?sessionKey=key", listener.local_addr().unwrap());
        tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = accept_async(stream).await.unwrap();
            // 구독이 끝난 뒤의 이벤트를 흉내
            tokio::time::sleep(Duration::from_millis(200)).await;
            let drops = r#"{"event":"DROPS","data":{"channelId":"c","count":2}}"#;
            ws.send(Message::text(r#"{"action":"PONG"}"#)).await.unwrap();
            ws.send(Message::text(drops)).await.unwrap();
            while ws.next().await.is_some() {}
        });
        url
    }

    #[tokio::test]
    async fn refreshes_tokens_and_subscribes_with_lowercase_paths() {
        let server = MockServer::start().await;
        let url = socket_url().await;
        Mock::given(path("/open/v1/sessions/auth"))
            .respond_with(ResponseTemplate::new(401))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(path("/open/v1/sessions/auth"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "content": { "url": url } })),
            )
            .mount(&server)
            .await;
        let tokens = json!({ "content": { "accessToken": "a2", "refreshToken": "r2" } });
        Mock::given(path("/auth/v1/token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(tokens))
            .mount(&server)
            .await;
        for kind in ["chat", "donation", "subscription"] {
            Mock::given(method("POST"))
                .and(path(format!("/open/v1/sessions/events/subscribe/{kind}")))
                .and(query_param("sessionKey", "key"))
                .respond_with(ResponseTemplate::new(200))
                .expect(1)
                .mount(&server)
                .await;
        }

        let saved = Arc::new(std::sync::Mutex::new(None));
        let store = saved.clone();
        let mut builder = Cime::builder("a1", "r1")
            .credentials("id", "secret")
            .on_tokens(move |tokens| *store.lock().unwrap() = Some(tokens.refresh.clone()));
        builder.base = server.uri();
        let mut connection = builder.connect().await.unwrap();
        assert_eq!(saved.lock().unwrap().as_deref(), Some("r2"));

        loop {
            if let Some(Event::Message(CimeEvent::Drops { count, .. })) = connection.next().await {
                assert_eq!(count, 2);
                break;
            }
        }
        connection.close().await;
    }

    #[tokio::test]
    async fn a_rejected_refresh_token_is_fatal() {
        let server = MockServer::start().await;
        Mock::given(path("/open/v1/sessions/auth"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        Mock::given(path("/auth/v1/token"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        let mut builder = Cime::builder("a", "used").credentials("id", "secret");
        builder.base = server.uri();
        let error = builder.connect().await.unwrap_err();
        assert!(error.is_fatal(), "{error}");
    }

    #[test]
    fn tokens_are_not_printed() {
        let tokens = Tokens { access: "secret-a".into(), refresh: "secret-r".into() };
        assert!(!format!("{:?}", CimeEvent::TokensRefreshed(tokens)).contains("secret"));
    }
}
