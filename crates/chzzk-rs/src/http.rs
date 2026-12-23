use std::fmt;
use std::sync::RwLock;
use std::time::Duration;

use reqwest::{Client, Method, StatusCode, header};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use streaming_core_rs::{Error, Result};

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 \
     (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36 Edg/122.0.0.0";

#[derive(Clone)]
pub struct ApiKey {
    pub client_id: String,
    pub client_secret: String,
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ApiKey(client_id={}, client_secret=***)", self.client_id)
    }
}

#[derive(Clone)]
pub struct NaverCookies {
    pub nid_aut: String,
    pub nid_ses: String,
}

impl fmt::Debug for NaverCookies {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NaverCookies(***)")
    }
}

#[derive(Clone)]
pub struct OAuthTokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
    /// 액세스 토큰 유효 시간(초).
    pub expires_in: Option<i64>,
}

impl fmt::Debug for OAuthTokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OAuthTokens(***)")
    }
}

#[derive(Debug, Clone)]
pub(crate) struct BaseUrls {
    pub api: String,
    pub game: String,
    pub open: String,
}

impl Default for BaseUrls {
    fn default() -> Self {
        Self {
            api: "https://api.chzzk.naver.com".into(),
            game: "https://comm-api.game.naver.com/nng_main".into(),
            open: "https://openapi.chzzk.naver.com".into(),
        }
    }
}

#[derive(Debug)]
pub(crate) struct Http {
    client: Client,
    pub base: BaseUrls,
    pub api_key: Option<ApiKey>,
    pub cookies: Option<NaverCookies>,
    tokens: RwLock<Option<OAuthTokens>>,
    refresh_lock: tokio::sync::Mutex<()>,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Auth {
    Bearer,
    NoBearer,
}

impl Http {
    pub fn new(
        api_key: Option<ApiKey>,
        cookies: Option<NaverCookies>,
        tokens: Option<OAuthTokens>,
        base: BaseUrls,
    ) -> Result<Self> {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(10))
            .timeout(Duration::from_secs(15))
            // Client-Secret 같은 헤더가 다른 호스트로 따라가지 않게 차단
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self {
            client,
            base,
            api_key,
            cookies,
            tokens: RwLock::new(tokens),
            refresh_lock: Default::default(),
        })
    }

    pub fn tokens(&self) -> Option<OAuthTokens> {
        self.tokens.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    pub fn set_tokens(&self, tokens: Option<OAuthTokens>) {
        *self.tokens.write().unwrap_or_else(|e| e.into_inner()) = tokens;
    }

    pub fn is_anonymous(&self) -> bool {
        self.cookies.is_none() && self.tokens().is_none()
    }

    pub fn is_oauth_only(&self) -> bool {
        self.cookies.is_none() && self.tokens().is_some()
    }

    pub fn require_login(&self, action: &str) -> Result<()> {
        if self.is_anonymous() {
            return Err(Error::NotLoggedIn(format!("can't {action} without logging in")));
        }
        Ok(())
    }

    pub fn require_oauth(&self, action: &str) -> Result<()> {
        self.require_login(action)?;
        if self.tokens().is_none() {
            return Err(Error::MissingAuth(format!("can't {action} without an OAuth token")));
        }
        Ok(())
    }

    pub fn require_cookies(&self, action: &str) -> Result<()> {
        self.require_login(action)?;
        if self.cookies.is_none() {
            return Err(Error::MissingAuth(format!("can't {action} without NID cookies")));
        }
        Ok(())
    }

    pub fn require_api_key(&self, action: &str) -> Result<&ApiKey> {
        self.api_key
            .as_ref()
            .ok_or_else(|| Error::MissingAuth(format!("can't {action} without the OpenAPI key")))
    }

    /// 요청하고 응답 봉투의 `content` 반환. 401이면 토큰 1회 갱신
    pub async fn request(
        &self,
        method: Method,
        url: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
        auth: Auth,
    ) -> Result<Value> {
        let access = match auth {
            Auth::Bearer => self.tokens().map(|t| t.access_token),
            Auth::NoBearer => None,
        };
        let response = self.execute(method.clone(), url, query, body, access.as_deref()).await?;
        if response.status() == StatusCode::UNAUTHORIZED
            && let Some(stale) = access
            && self.api_key.is_some()
            && self.tokens().is_some_and(|t| t.refresh_token.is_some())
        {
            self.refresh(&stale).await?;
            let fresh = self.tokens().map(|t| t.access_token);
            return unwrap(self.execute(method, url, query, body, fresh.as_deref()).await?).await;
        }
        unwrap(response).await
    }

    pub async fn get(&self, url: &str, query: &[(&str, String)], auth: Auth) -> Result<Value> {
        self.request(Method::GET, url, query, None, auth).await
    }

    pub async fn post(&self, url: &str, body: Value, auth: Auth) -> Result<Value> {
        self.request(Method::POST, url, &[], Some(&body), auth).await
    }

    async fn execute(
        &self,
        method: Method,
        url: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
        access: Option<&str>,
    ) -> Result<reqwest::Response> {
        let mut request = self.client.request(method, url);
        if !query.is_empty() {
            request = request.query(query);
        }
        if let Some(key) = &self.api_key {
            request = request
                .header("Client-Id", &key.client_id)
                .header("Client-Secret", &key.client_secret);
        }
        if let Some(c) = &self.cookies {
            request = request
                .header(header::COOKIE, format!("NID_AUT={}; NID_SES={}", c.nid_aut, c.nid_ses));
        }
        if let Some(token) = access {
            request = request.bearer_auth(token);
        }
        if let Some(body) = body {
            request = request.json(body);
        }
        Ok(request.send().await?)
    }

    pub async fn issue_token(
        &self,
        grant_type: &str,
        action: &str,
        parameters: &[(&str, &str)],
    ) -> Result<OAuthTokens> {
        let key = self.require_api_key(action)?;
        let mut body = json!({
            "grantType": grant_type,
            "clientId": key.client_id,
            "clientSecret": key.client_secret,
        });
        for (name, value) in parameters {
            body[*name] = json!(value);
        }
        let url = format!("{}/auth/v1/token", self.base.open);
        // request()를 다시 거치면 재귀가 되므로 직접 실행
        let content =
            unwrap(self.execute(Method::POST, &url, &[], Some(&body), None).await?).await?;
        let access_token = content["accessToken"]
            .as_str()
            .ok_or_else(|| Error::Parse("the token response has no accessToken".into()))?;
        let expires = &content["expiresIn"];
        Ok(OAuthTokens {
            access_token: access_token.into(),
            refresh_token: content["refreshToken"].as_str().map(Into::into),
            expires_in: expires.as_i64().or_else(|| expires.as_str()?.parse().ok()),
        })
    }

    /// 동시에 401이 나도 한 번만 갱신
    pub async fn refresh(&self, stale_access: &str) -> Result<()> {
        let _guard = self.refresh_lock.lock().await;
        let Some(current) = self.tokens() else { return Ok(()) };
        if current.access_token != stale_access {
            return Ok(());
        }
        let Some(refresh_token) = current.refresh_token else { return Ok(()) };
        let mut renewed = self
            .issue_token("refresh_token", "refresh the token", &[("refreshToken", &refresh_token)])
            .await?;
        renewed.refresh_token.get_or_insert(refresh_token);
        self.set_tokens(Some(renewed));
        Ok(())
    }
}

async fn unwrap(response: reqwest::Response) -> Result<Value> {
    let status = response.status();
    let text = response.text().await?;
    let envelope: Option<Value> = serde_json::from_str(&text).ok().filter(Value::is_object);
    let message = envelope.as_ref().and_then(|e| e["message"].as_str()).map(ToOwned::to_owned);

    if !status.is_success() {
        let status = status.as_u16();
        return Err(match status {
            401 | 403 => Error::Unauthorized {
                status,
                message: message.unwrap_or_else(|| "check the credentials and API scopes".into()),
            },
            404 => Error::NotFound(message.unwrap_or_else(|| "not found".into())),
            _ => Error::Api {
                status,
                code: None,
                message: message.unwrap_or_else(|| text.chars().take(300).collect()),
            },
        });
    }

    let mut envelope = envelope.ok_or_else(|| Error::Parse("unexpected response body".into()))?;
    if let Some(code) = envelope["code"].as_i64()
        && code != 200
    {
        return Err(Error::Api {
            status: status.as_u16(),
            code: Some(code),
            message: message.unwrap_or_default(),
        });
    }
    Ok(envelope["content"].take())
}

/// `null` 필드는 없는 것으로 보고 기본값 사용 (chzzk4k의 `coerceInputValues`).
pub(crate) fn strip_nulls(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.retain(|_, v| !v.is_null());
            map.values_mut().for_each(strip_nulls);
        }
        Value::Array(items) => items.iter_mut().for_each(strip_nulls),
        _ => {}
    }
}

pub(crate) fn decode<T: DeserializeOwned>(mut value: Value) -> Result<T> {
    strip_nulls(&mut value);
    Ok(serde_json::from_value(value)?)
}

/// `content`가 `null`이면 [`Error::NotFound`].
pub(crate) fn decode_found<T: DeserializeOwned>(value: Value, missing: &str) -> Result<T> {
    if value.is_null() {
        return Err(Error::NotFound(missing.into()));
    }
    decode(value)
}
