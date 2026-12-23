use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::json;

use super::channels::decode_list;
use super::require_size;
use crate::http::{Auth, Http, decode};
use crate::models::*;
use crate::{Error, Result};

#[derive(Debug)]
pub struct Categories<'a>(pub(crate) &'a Http);

impl Categories<'_> {
    pub async fn search(&self, query: &str, size: u32) -> Result<Vec<Category>> {
        if query.trim().is_empty() {
            return Err(Error::InvalidArgument("query must not be blank".into()));
        }
        require_size(size, 50)?;
        self.0.require_api_key("search categories")?;
        let url = format!("{}/open/v1/categories/search", self.0.base.open);
        let query = [("query", query.to_owned()), ("size", size.to_string())];
        let mut content = self.0.get(&url, &query, Auth::NoBearer).await?;
        decode_list(content["data"].take())
    }
}

#[derive(Debug)]
pub struct Restrictions<'a>(pub(crate) &'a Http);

impl Restrictions<'_> {
    pub async fn list(
        &self,
        size: u32,
        next: Option<&str>,
    ) -> Result<CursorPage<RestrictedChannel>> {
        require_size(size, 30)?;
        self.0.require_oauth("fetch restricted channels")?;
        let url = format!("{}/open/v1/restrict-channels", self.0.base.open);
        let mut query = vec![("size", size.to_string())];
        if let Some(next) = next {
            query.push(("next", next.into()));
        }
        let mut content = self.0.get(&url, &query, Auth::Bearer).await?;
        Ok(CursorPage {
            next: content["page"]["next"].as_str().map(Into::into),
            items: decode_list(content["data"].take())?,
        })
    }

    async fn change(
        &self,
        method: Method,
        path: &str,
        target: &str,
        chat: Option<&str>,
    ) -> Result<()> {
        self.0.require_oauth("change restrictions")?;
        let mut body = json!({ "targetChannelId": target });
        if let Some(chat) = chat {
            body["chatChannelId"] = json!(chat);
        }
        let url = format!("{}/open/v1/{path}", self.0.base.open);
        self.0.request(method, &url, &[], Some(&body), Auth::Bearer).await?;
        Ok(())
    }

    pub async fn add(&self, target_channel_id: &str) -> Result<()> {
        self.change(Method::POST, "restrict-channels", target_channel_id, None).await
    }

    pub async fn remove(&self, target_channel_id: &str) -> Result<()> {
        self.change(Method::DELETE, "restrict-channels", target_channel_id, None).await
    }

    pub async fn add_temporary(
        &self,
        target_channel_id: &str,
        chat_channel_id: &str,
    ) -> Result<()> {
        let chat = Some(chat_channel_id);
        self.change(Method::POST, "temporary-restrict-channels", target_channel_id, chat).await
    }

    pub async fn remove_temporary(
        &self,
        target_channel_id: &str,
        chat_channel_id: &str,
    ) -> Result<()> {
        let chat = Some(chat_channel_id);
        self.change(Method::DELETE, "temporary-restrict-channels", target_channel_id, chat).await
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionType {
    User,
    Client,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SessionEventType {
    Chat,
    Donation,
    Subscription,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SubscribedEvent {
    #[serde(deserialize_with = "lenient")]
    pub event_type: Option<SessionEventType>,
    pub channel_id: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SessionInfo {
    pub session_key: String,
    pub connected_date: Option<String>,
    pub disconnected_date: Option<String>,
    pub subscribed_events: Vec<SubscribedEvent>,
}

#[derive(Debug)]
pub struct Sessions<'a>(pub(crate) &'a Http);

impl Sessions<'_> {
    fn url(&self, tail: &str) -> String {
        format!("{}/open/v1/sessions{tail}", self.0.base.open)
    }

    pub async fn create_url(&self, kind: SessionType) -> Result<String> {
        let content = match kind {
            SessionType::User => {
                self.0.require_oauth("create a user session")?;
                self.0.get(&self.url("/auth"), &[], Auth::Bearer).await?
            }
            SessionType::Client => {
                self.0.require_api_key("create a client session")?;
                self.0.get(&self.url("/auth/client"), &[], Auth::NoBearer).await?
            }
        };
        content["url"]
            .as_str()
            .map(Into::into)
            .ok_or_else(|| Error::Unavailable("the session url is missing".into()))
    }

    pub async fn list(&self, kind: SessionType, page: u32, size: u32) -> Result<Page<SessionInfo>> {
        require_size(size, 50)?;
        let query = [("page", page.to_string()), ("size", size.to_string())];
        let content = match kind {
            SessionType::User => {
                self.0.require_oauth("fetch user sessions")?;
                self.0.get(&self.url(""), &query, Auth::Bearer).await?
            }
            SessionType::Client => {
                self.0.require_api_key("fetch client sessions")?;
                self.0.get(&self.url("/client"), &query, Auth::NoBearer).await?
            }
        };
        decode(content)
    }

    async fn event(&self, action: &str, session_key: &str, event: SessionEventType) -> Result<()> {
        self.0.require_oauth("change session event subscriptions")?;
        let name = match event {
            SessionEventType::Chat => "chat",
            SessionEventType::Donation => "donation",
            SessionEventType::Subscription => "subscription",
        };
        let url = self.url(&format!("/events/{action}/{name}"));
        let query = [("sessionKey", session_key.to_owned())];
        self.0.request(Method::POST, &url, &query, None, Auth::Bearer).await?;
        Ok(())
    }

    pub async fn subscribe(&self, session_key: &str, event: SessionEventType) -> Result<()> {
        self.event("subscribe", session_key, event).await
    }

    pub async fn unsubscribe(&self, session_key: &str, event: SessionEventType) -> Result<()> {
        self.event("unsubscribe", session_key, event).await
    }
}

#[derive(Debug)]
pub struct Users<'a>(pub(crate) &'a Http);

impl Users<'_> {
    pub async fn me(&self) -> Result<User> {
        self.0.require_login("fetch the logged-in user")?;
        let oauth_only = self.0.is_oauth_only();
        let url = if oauth_only {
            format!("{}/open/v1/users/me", self.0.base.open)
        } else {
            format!("{}/v1/user/getUserStatus", self.0.base.game)
        };
        let content = self.0.get(&url, &[], Auth::Bearer).await?;
        if content.is_null() {
            return Err(Error::NotFound("failed to fetch the user".into()));
        }
        let text = |key: &str| content[key].as_str().map(String::from);
        let flag = |key: &str| content[key].as_bool().unwrap_or(false);
        Ok(if oauth_only {
            let nickname = text("nickname");
            User {
                user_id: text("channelId"),
                has_profile: nickname.is_some(),
                nickname,
                profile_image_url: None,
                verified_mark: false,
                logged_in: true,
            }
        } else {
            User {
                user_id: text("userIdHash"),
                nickname: text("nickname"),
                profile_image_url: text("profileImageUrl"),
                has_profile: flag("hasProfile"),
                verified_mark: flag("verifiedMark"),
                logged_in: flag("loggedIn"),
            }
        })
    }
}
