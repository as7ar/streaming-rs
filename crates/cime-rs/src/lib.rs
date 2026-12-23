#![doc = include_str!("../README.md")]

use std::convert::Infallible;
use std::time::Duration;

use serde_json::{Value, json};
use streaming_core_rs::socket::{self, Actions, Options, Protocol};
pub use streaming_core_rs::{Connection, Error, Event, Result};

const BASE: &str = "https://ci.me/api/openapi";

#[derive(Debug, Clone, PartialEq)]
pub struct Tokens {
    pub access: String,
    pub refresh: String,
}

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
    TokensRefreshed(Tokens),
}

#[derive(Clone)]
pub struct Builder {
    tokens: Tokens,
    credentials: Option<(String, String)>,
    kinds: Vec<String>,
    base: String,
    options: Options,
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
            kinds: vec!["CHAT".into(), "DONATION".into(), "SUBSCRIPTION".into()],
            base: BASE.into(),
            options: Options::default(),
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
        let body = json_response(response).await?;
        let access = text(&body["content"]["accessToken"]);
        let refresh = text(&body["content"]["refreshToken"]);
        if access.is_empty() || refresh.is_empty() {
            return Err(Error::Parse("CIME token response is incomplete".into()));
        }
        self.tokens = Tokens { access, refresh };
        self.refreshed = true;
        Ok(())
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
        if self.refreshed {
            actions.emit.push(CimeEvent::TokensRefreshed(self.tokens.clone()));
            self.refreshed = false;
        }
        actions.ready = true;
    }

    async fn on_ready(&mut self) -> Result<Vec<Error>> {
        let mut errors = Vec::new();
        let mut accepted = 0;
        for kind in &self.kinds {
            let response = self
                .client
                .post(format!("{}/open/v1/sessions/events/subscribe/{}", self.base, kind))
                .query(&[("sessionKey", &self.session_key)])
                .bearer_auth(&self.tokens.access)
                .send()
                .await?;
            match json_response(response).await {
                Ok(_) => accepted += 1,
                Err(Error::Api { status: 403, message, .. })
                    if message.contains("Insufficient scope") =>
                {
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
            _ => return Ok(()),
        };
        actions.emit.push(event);
        Ok(())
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
