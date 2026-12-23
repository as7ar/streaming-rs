//! API 응답 모델. 모르는 필드는 무시하고, 빠지거나 `null`인 값은 기본값

use serde::de::{DeserializeOwned, Deserializer};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 모르는 enum 값이나 문자열로 온 숫자에도 실패하지 않게 읽기
pub(crate) fn lenient<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned + Default,
{
    let value = Value::deserialize(deserializer)?;
    let parsed = value.as_str().and_then(|s| serde_json::from_str::<Value>(s).ok());
    Ok(T::deserialize(value).ok().or_else(|| T::deserialize(parsed?).ok()).unwrap_or_default())
}

macro_rules! model {
    ($($(#[$m:meta])* pub struct $name:ident { $($body:tt)* })*) => {$(
        $(#[$m])*
        #[derive(Debug, Clone, Default, PartialEq, Deserialize)]
        #[serde(rename_all = "camelCase", default)]
        pub struct $name { $($body)* }
    )*};
}

/// 페이지 번호로 나뉜 목록. `page`는 0부터
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", default, bound(deserialize = "T: Deserialize<'de>"))]
pub struct Page<T> {
    #[serde(rename = "data")]
    pub items: Vec<T>,
    pub page: u32,
    pub total_count: u64,
    pub total_pages: u32,
}

impl<T> Default for Page<T> {
    fn default() -> Self {
        Self { items: Vec::new(), page: 0, total_count: 0, total_pages: 0 }
    }
}

impl<T> Page<T> {
    pub fn has_next(&self) -> bool {
        self.page + 1 < self.total_pages
    }
}

#[derive(Debug, Clone)]
pub struct CursorPage<T> {
    pub items: Vec<T>,
    pub next: Option<String>,
}

impl<T> CursorPage<T> {
    pub fn has_next(&self) -> bool {
        self.next.as_deref().is_some_and(|n| !n.is_empty())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum CategoryType {
    Game,
    Sports,
    Etc,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChatAvailableCondition {
    #[default]
    None,
    RealName,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ChatAvailableGroup {
    #[default]
    All,
    Follower,
    Manager,
    Subscriber,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum ChannelRole {
    #[serde(rename = "STREAMING_CHANNEL_OWNER")]
    ChannelOwner,
    #[serde(rename = "STREAMING_CHANNEL_MANAGER")]
    ChannelManager,
    #[serde(rename = "STREAMING_CHAT_MANAGER")]
    ChatManager,
    #[serde(rename = "STREAMING_SETTLEMENT_MANAGER")]
    SettlementManager,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubscriberSort {
    Recent,
    Longer,
}

model! {
    pub struct Category {
        #[serde(deserialize_with = "lenient")]
        pub category_type: Option<CategoryType>,
        pub category_id: String,
        pub category_value: String,
        pub poster_image_url: Option<String>,
    }

    pub struct Channel {
        pub channel_id: String,
        pub channel_name: String,
        pub channel_image_url: Option<String>,
        pub verified_mark: bool,
        pub channel_description: String,
        #[serde(deserialize_with = "lenient")]
        pub follower_count: u64,
        #[serde(rename = "openLive")]
        pub is_live: bool,
    }

    pub struct ChatRules {
        pub agree: bool,
        pub channel_id: Option<String>,
        pub rule: Option<String>,
        pub updated_date: Option<String>,
        pub service_agree: bool,
    }

    pub struct ChannelSummary {
        pub channel_id: String,
        pub channel_name: String,
        pub channel_image_url: Option<String>,
        pub verified_mark: bool,
        pub personal_data: Option<ChannelPersonalData>,
    }

    pub struct ChannelPersonalData {
        pub following: Option<FollowingInfo>,
        pub private_user_block: bool,
    }

    pub struct FollowingInfo {
        pub following: bool,
        pub notification: bool,
        pub follow_date: Option<String>,
    }

    pub struct Follower {
        pub channel_id: String,
        pub channel_name: String,
        pub created_date: Option<String>,
    }

    pub struct Subscriber {
        pub channel_id: String,
        pub channel_name: String,
        #[serde(deserialize_with = "lenient")]
        pub month: u32,
        #[serde(deserialize_with = "lenient")]
        pub tier_no: u32,
        pub created_date: Option<String>,
    }

    pub struct ChannelManager {
        pub manager_channel_id: String,
        pub manager_channel_name: String,
        #[serde(deserialize_with = "lenient")]
        pub user_role: Option<ChannelRole>,
        pub created_date: Option<String>,
    }

    pub struct EmojiPack {
        pub emoji_pack_id: String,
        pub emoji_pack_name: String,
        pub emoji_pack_image_url: Option<String>,
        pub emoji_pack_locked: bool,
        pub emojis: Vec<Emoji>,
    }

    pub struct Emoji {
        pub emoji_id: String,
        pub image_url: Option<String>,
    }

    pub struct LiveStatus {
        pub live_title: Option<String>,
        pub status: Option<String>,
        #[serde(deserialize_with = "lenient")]
        pub concurrent_user_count: u64,
        #[serde(deserialize_with = "lenient")]
        pub accumulate_count: u64,
        pub paid_promotion: bool,
        pub adult: bool,
        pub clip_active: bool,
        pub chat_channel_id: Option<String>,
        pub tags: Vec<String>,
        pub category_type: Option<String>,
        pub live_category: Option<String>,
        pub live_category_value: Option<String>,
        pub live_polling_status_json: Option<String>,
        pub fault_status: Option<Value>,
        pub user_adult_status: Option<Value>,
        pub chat_active: bool,
        pub chat_available_group: Option<String>,
        pub chat_available_condition: Option<String>,
        #[serde(deserialize_with = "lenient")]
        pub min_follower_minute: u32,
        pub chat_donation_ranking_exposure: bool,
    }

    pub struct LiveDetail {
        #[serde(deserialize_with = "lenient")]
        pub live_id: u64,
        pub live_title: Option<String>,
        pub status: Option<String>,
        pub live_image_url: Option<String>,
        pub default_thumbnail_image_url: Option<String>,
        #[serde(deserialize_with = "lenient")]
        pub concurrent_user_count: u64,
        #[serde(deserialize_with = "lenient")]
        pub accumulate_count: u64,
        pub open_date: Option<String>,
        pub close_date: Option<String>,
        pub adult: bool,
        pub chat_channel_id: Option<String>,
        pub tags: Vec<String>,
        pub category_type: Option<String>,
        pub live_category: Option<String>,
        pub live_category_value: Option<String>,
        pub chat_active: bool,
        pub chat_available_group: Option<String>,
        pub chat_available_condition: Option<String>,
        #[serde(deserialize_with = "lenient")]
        pub min_follower_minute: u32,
        pub channel: Option<LiveChannel>,
    }

    pub struct LiveChannel {
        pub channel_id: Option<String>,
        pub channel_name: String,
        pub channel_image_url: Option<String>,
        pub verified_mark: bool,
    }

    pub struct LiveSummary {
        #[serde(deserialize_with = "lenient")]
        pub live_id: u64,
        pub live_title: String,
        pub live_thumbnail_image_url: Option<String>,
        #[serde(deserialize_with = "lenient")]
        pub concurrent_user_count: u64,
        pub open_date: Option<String>,
        pub adult: bool,
        pub tags: Vec<String>,
        #[serde(deserialize_with = "lenient")]
        pub category_type: Option<CategoryType>,
        pub live_category: Option<String>,
        pub live_category_value: Option<String>,
        pub channel_id: String,
        pub channel_name: String,
        pub channel_image_url: Option<String>,
    }

    pub struct LiveSetting {
        pub default_live_title: String,
        pub category: Option<Category>,
        pub tags: Vec<String>,
    }

    pub struct RestrictedChannel {
        pub restricted_channel_id: String,
        pub restricted_channel_name: String,
        pub created_date: Option<String>,
        pub release_date: Option<String>,
    }
}

impl LiveStatus {
    pub fn is_online(&self) -> bool {
        self.status.as_deref().is_some_and(|s| s.eq_ignore_ascii_case("open"))
    }
}

impl LiveDetail {
    pub fn is_online(&self) -> bool {
        self.status.as_deref().is_some_and(|s| s.eq_ignore_ascii_case("open"))
    }

    /// 썸네일 주소의 `{type}`을 `480`, `1080` 같은 값으로 치환
    pub fn live_image_url_of(&self, size: &str) -> Option<String> {
        self.live_image_url.as_ref().map(|u| u.replace("{type}", size))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChatSettings {
    #[serde(deserialize_with = "lenient")]
    pub chat_available_condition: ChatAvailableCondition,
    #[serde(deserialize_with = "lenient")]
    pub chat_available_group: ChatAvailableGroup,
    #[serde(deserialize_with = "lenient")]
    pub min_follower_minute: u32,
    pub allow_subscriber_in_follower_mode: bool,
    #[serde(deserialize_with = "lenient")]
    pub chat_slow_mode_sec: u32,
    pub chat_emoji_mode: bool,
}

impl ChatSettings {
    pub const MIN_FOLLOWER_MINUTES: [u32; 13] =
        [0, 5, 10, 30, 60, 1440, 10080, 43200, 86400, 129600, 172800, 216000, 259200];
    pub const SLOW_MODE_SECONDS: [u32; 8] = [0, 3, 5, 10, 30, 60, 120, 300];
}

#[derive(Debug, Clone, PartialEq)]
pub struct User {
    pub user_id: Option<String>,
    pub nickname: Option<String>,
    pub profile_image_url: Option<String>,
    pub has_profile: bool,
    pub verified_mark: bool,
    pub logged_in: bool,
}
