use reqwest::Method;
use serde_json::{Map, json};

use super::channels::decode_list;
use super::{path_id, require_size};
use crate::http::{Auth, Http, decode, decode_found};
use crate::models::*;
use crate::{Error, Result};

/// 방송 설정에서 바꿀 값만 입력
#[derive(Debug, Clone, Default)]
pub struct LiveSettingUpdate {
    pub default_live_title: Option<String>,
    pub category_type: Option<CategoryType>,
    pub category_id: Option<String>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug)]
pub struct Lives<'a>(pub(crate) &'a Http);

impl Lives<'_> {
    async fn channel_content(
        &self,
        path: &str,
        channel_id: &str,
        tail: &str,
    ) -> Result<serde_json::Value> {
        let url = format!("{}/{path}/channels/{}/{tail}", self.0.base.api, path_id(channel_id)?);
        self.0.get(&url, &[], Auth::Bearer).await
    }

    pub async fn status(&self, channel_id: &str) -> Result<LiveStatus> {
        let content = self.channel_content("polling/v2", channel_id, "live-status").await?;
        decode_found(content, &format!("channel does not exist: {channel_id}"))
    }

    pub async fn detail(&self, channel_id: &str) -> Result<LiveDetail> {
        let content = self.channel_content("service/v2", channel_id, "live-detail").await?;
        decode_found(content, &format!("channel does not exist: {channel_id}"))
    }

    pub async fn chat_channel_id(&self, channel_id: &str) -> Result<String> {
        let content = self.channel_content("service/v3", channel_id, "live-detail").await?;
        if content.is_null() {
            return Err(Error::NotFound(format!("channel does not exist: {channel_id}")));
        }
        content["chatChannelId"].as_str().map(Into::into).ok_or_else(|| {
            Error::Unavailable(
                "no chatChannelId (age-restricted channels need NID cookies or OAuth)".into(),
            )
        })
    }

    pub async fn list(&self, size: u32, next: Option<&str>) -> Result<CursorPage<LiveSummary>> {
        require_size(size, 20)?;
        self.0.require_api_key("fetch the live list")?;
        let url = format!("{}/open/v1/lives", self.0.base.open);
        let mut query = vec![("size", size.to_string())];
        if let Some(next) = next {
            query.push(("next", next.into()));
        }
        let mut content = self.0.get(&url, &query, Auth::NoBearer).await?;
        Ok(CursorPage {
            next: content["page"]["next"].as_str().map(Into::into),
            items: decode_list(content["data"].take())?,
        })
    }

    pub async fn setting(&self) -> Result<LiveSetting> {
        self.0.require_oauth("fetch the live setting")?;
        let url = format!("{}/open/v1/lives/setting", self.0.base.open);
        decode(self.0.get(&url, &[], Auth::Bearer).await?)
    }

    pub async fn update_setting(&self, update: LiveSettingUpdate) -> Result<()> {
        if update.default_live_title.as_deref().is_some_and(|t| t.trim().is_empty()) {
            return Err(Error::InvalidArgument("default_live_title must not be blank".into()));
        }
        self.0.require_oauth("update the live setting")?;
        let mut body = Map::new();
        if let Some(v) = update.default_live_title {
            body.insert("defaultLiveTitle".into(), json!(v));
        }
        if let Some(v) = update.category_type {
            body.insert("categoryType".into(), json!(v));
        }
        if let Some(v) = update.category_id {
            body.insert("categoryId".into(), json!(v));
        }
        if let Some(v) = update.tags {
            body.insert("tags".into(), json!(v));
        }
        let url = format!("{}/open/v1/lives/setting", self.0.base.open);
        self.0.request(Method::PATCH, &url, &[], Some(&body.into()), Auth::Bearer).await?;
        Ok(())
    }

    pub async fn stream_key(&self) -> Result<String> {
        self.0.require_oauth("fetch the stream key")?;
        let url = format!("{}/open/v1/streams/key", self.0.base.open);
        let content = self.0.get(&url, &[], Auth::Bearer).await?;
        content["streamKey"]
            .as_str()
            .map(Into::into)
            .ok_or_else(|| Error::NotFound("the stream key is missing".into()))
    }
}
