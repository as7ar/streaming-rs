use futures_util::future::try_join_all;
use serde_json::Value;

use super::{path_id, require_size};
use crate::http::{Auth, Http, decode, decode_found};
use crate::models::*;
use crate::{Error, Result};

#[derive(Debug)]
pub struct Channels<'a>(pub(crate) &'a Http);

impl Channels<'_> {
    pub async fn get(&self, channel_id: &str) -> Result<Channel> {
        let url = format!("{}/service/v1/channels/{}", self.0.base.api, path_id(channel_id)?);
        let content = self.0.get(&url, &[], Auth::Bearer).await?;
        if content["channelId"].as_str().is_none() {
            return Err(Error::NotFound(format!("channel does not exist: {channel_id}")));
        }
        decode(content)
    }

    pub async fn get_all(&self, channel_ids: &[&str]) -> Result<Vec<Channel>> {
        try_join_all(channel_ids.iter().map(|id| self.get(id))).await
    }

    /// OpenAPI로 한 번에 최대 20개 조회
    pub async fn get_via_open_api(&self, channel_ids: &[&str]) -> Result<Vec<Channel>> {
        if channel_ids.len() > 20 {
            return Err(Error::InvalidArgument("at most 20 channels".into()));
        }
        self.0.require_api_key("fetch channels via OpenAPI")?;
        let url = format!("{}/open/v1/channels", self.0.base.open);
        let query = [("channelIds", channel_ids.join(","))];
        let mut content = self.0.get(&url, &query, Auth::NoBearer).await?;
        decode_list(content["data"].take())
    }

    pub async fn chat_rules(&self, channel_id: &str) -> Result<ChatRules> {
        let url =
            format!("{}/service/v1/channels/{}/chat-rules", self.0.base.api, path_id(channel_id)?);
        let missing = format!("channel or its rules do not exist: {channel_id}");
        let rules: ChatRules = decode_found(self.0.get(&url, &[], Auth::Bearer).await?, &missing)?;
        if rules.updated_date.is_none() {
            return Err(Error::NotFound(missing));
        }
        Ok(rules)
    }

    pub async fn emoji_pack(&self, channel_id: &str) -> Result<Option<EmojiPack>> {
        let url =
            format!("{}/service/v1/channels/{}/emoji-packs", self.0.base.api, path_id(channel_id)?);
        let content = self.0.get(&url, &[], Auth::Bearer).await?;
        content["subscriptionEmojiPacks"]
            .as_array()
            .and_then(|packs| packs.iter().find(|p| p["emojiPackId"] == channel_id))
            .map(|pack| decode(pack.clone()))
            .transpose()
    }

    pub async fn followers(&self, page: u32, size: u32) -> Result<Page<Follower>> {
        require_size(size, 50)?;
        self.0.require_oauth("fetch followers")?;
        let url = format!("{}/open/v1/channels/followers", self.0.base.open);
        let query = [("page", page.to_string()), ("size", size.to_string())];
        decode(self.0.get(&url, &query, Auth::Bearer).await?)
    }

    pub async fn subscribers(
        &self,
        page: u32,
        size: u32,
        sort: Option<SubscriberSort>,
    ) -> Result<Page<Subscriber>> {
        require_size(size, 50)?;
        self.0.require_oauth("fetch subscribers")?;
        let url = format!("{}/open/v1/channels/subscribers", self.0.base.open);
        let mut query = vec![("page", page.to_string()), ("size", size.to_string())];
        if let Some(sort) = sort {
            let name = match sort {
                SubscriberSort::Recent => "RECENT",
                SubscriberSort::Longer => "LONGER",
            };
            query.push(("sort", name.into()));
        }
        decode(self.0.get(&url, &query, Auth::Bearer).await?)
    }

    pub async fn managers(&self) -> Result<Vec<ChannelManager>> {
        self.0.require_oauth("fetch channel managers")?;
        let url = format!("{}/open/v1/channels/streaming-roles", self.0.base.open);
        let mut content = self.0.get(&url, &[], Auth::Bearer).await?;
        decode_list(content["data"].take())
    }

    /// 팔로우 중인 채널 (쿠키 필요).
    pub async fn followings(&self) -> Result<Vec<ChannelSummary>> {
        self.0.require_cookies("fetch following channels")?;
        let url = format!("{}/service/v1/channels/followings", self.0.base.api);
        let content = self.0.get(&url, &[], Auth::Bearer).await?;
        unwrap_channels(content, "followingList")
    }

    pub async fn following_status(&self, channel_id: &str) -> Result<Option<FollowingInfo>> {
        self.0.require_cookies("fetch the following status")?;
        let url =
            format!("{}/service/v1/channels/{}/follow", self.0.base.api, path_id(channel_id)?);
        let mut content = self.0.get(&url, &[], Auth::Bearer).await?;
        let channel: ChannelSummary = decode_found(content["channel"].take(), "channel not found")?;
        Ok(channel.personal_data.and_then(|p| p.following))
    }

    pub async fn recommendations(&self) -> Result<Vec<ChannelSummary>> {
        self.0.require_cookies("fetch recommendation channels")?;
        let url = format!("{}/service/v1/home/recommendation-channels", self.0.base.api);
        let content = self.0.get(&url, &[], Auth::Bearer).await?;
        unwrap_channels(content, "recommendationChannels")
    }
}

/// `data`가 없거나 `null`이면 빈 목록.
pub(super) fn decode_list<T: serde::de::DeserializeOwned>(value: Value) -> Result<Vec<T>> {
    if value.is_null() { Ok(Vec::new()) } else { decode(value) }
}

fn unwrap_channels(mut content: Value, field: &str) -> Result<Vec<ChannelSummary>> {
    if content.is_null() {
        return Err(Error::NotFound(format!("failed to fetch {field}")));
    }
    let items: Vec<Value> = decode_list(content[field].take())?;
    items.into_iter().map(|mut item| decode_found(item["channel"].take(), "no channel")).collect()
}
