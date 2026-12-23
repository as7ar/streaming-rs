use std::time::Duration;

use serde_json::Value;

use crate::{Error, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct TwitchUser {
    pub id: String,
    pub login: String,
    pub display_name: String,
}

/// Helix API. 개발자 콘솔의 Client ID와 액세스 토큰 필요
#[derive(Clone)]
pub struct Helix {
    http: reqwest::Client,
    client_id: String,
    token: String,
    base: String,
}

impl std::fmt::Debug for Helix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Helix(***)")
    }
}

impl Helix {
    pub fn new(client_id: impl Into<String>, access_token: impl Into<String>) -> Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(15))
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
            client_id: client_id.into(),
            token: access_token.into(),
            base: "https://api.twitch.tv/helix".into(),
        })
    }

    #[doc(hidden)]
    pub fn base_url(mut self, base: impl Into<String>) -> Self {
        self.base = base.into();
        self
    }

    async fn send(&self, request: reqwest::RequestBuilder) -> Result<Value> {
        let response =
            request.header("Client-Id", &self.client_id).bearer_auth(&self.token).send().await?;
        let status = response.status().as_u16();
        let body: Value = response.json().await.unwrap_or_default();
        let message = body["message"].as_str().unwrap_or_default().to_owned();
        match status {
            200..=299 => Ok(body),
            401 | 403 => Err(Error::Unauthorized { status, message }),
            _ => Err(Error::Api { status, code: None, message }),
        }
    }

    async fn get(&self, path: &str, query: &[(&str, &str)]) -> Result<Value> {
        self.send(self.http.get(format!("{}/{path}", self.base)).query(query)).await
    }

    pub(crate) async fn post(&self, path: &str, body: &Value) -> Result<Value> {
        self.send(self.http.post(format!("{}/{path}", self.base)).json(body)).await
    }

    async fn user(&self, key: &str, value: &str) -> Result<TwitchUser> {
        let body = self.get("users", &[(key, value)]).await?;
        let user = &body["data"][0];
        let text = |k: &str| user[k].as_str().map(String::from);
        match (text("id"), text("login"), text("display_name")) {
            (Some(id), Some(login), Some(display_name)) => {
                Ok(TwitchUser { id, login, display_name })
            }
            _ => Err(Error::NotFound(format!("user does not exist: {value}"))),
        }
    }

    pub async fn user_by_id(&self, id: &str) -> Result<TwitchUser> {
        self.user("id", id).await
    }

    pub async fn user_by_login(&self, login: &str) -> Result<TwitchUser> {
        self.user("login", login).await
    }

    pub async fn follower_total(&self, broadcaster_id: &str) -> Result<u64> {
        let body = self.get("channels/followers", &[("broadcaster_id", broadcaster_id)]).await?;
        body["total"].as_u64().ok_or_else(|| Error::Parse("no follower total".into()))
    }

    pub async fn is_live(&self, broadcaster_id: &str) -> Result<bool> {
        let body = self.get("streams", &[("user_id", broadcaster_id)]).await?;
        Ok(body["data"].as_array().is_some_and(|streams| !streams.is_empty()))
    }
}
