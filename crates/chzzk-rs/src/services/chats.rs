use reqwest::Method;
use serde_json::json;

use crate::http::{Auth, Http, decode};
use crate::models::ChatSettings;
use crate::{Error, Result};

#[derive(Debug)]
pub struct Chats<'a>(pub(crate) &'a Http);

fn require_message(message: &str) -> Result<()> {
    if message.trim().is_empty() {
        return Err(Error::InvalidArgument("message must not be blank".into()));
    }
    // Kotlin `length`와 같은 UTF-16 단위.
    if message.encode_utf16().count() > 100 {
        return Err(Error::InvalidArgument("message must be at most 100 characters".into()));
    }
    Ok(())
}

impl Chats<'_> {
    fn url(&self, tail: &str) -> String {
        format!("{}/open/v1/chats/{tail}", self.0.base.open)
    }

    pub async fn send(&self, message: &str) -> Result<String> {
        require_message(message)?;
        self.0.require_oauth("send chat")?;
        let content =
            self.0.post(&self.url("send"), json!({ "message": message }), Auth::Bearer).await?;
        content["messageId"]
            .as_str()
            .map(Into::into)
            .ok_or_else(|| Error::Parse("the messageId is missing".into()))
    }

    pub async fn post_notice(&self, message: &str) -> Result<()> {
        require_message(message)?;
        self.0.require_oauth("post a chat notice")?;
        self.0.post(&self.url("notice"), json!({ "message": message }), Auth::Bearer).await?;
        Ok(())
    }

    pub async fn pin_notice(&self, message_id: &str) -> Result<()> {
        self.0.require_oauth("pin a chat notice")?;
        self.0.post(&self.url("notice"), json!({ "messageId": message_id }), Auth::Bearer).await?;
        Ok(())
    }

    pub async fn settings(&self) -> Result<ChatSettings> {
        self.0.require_oauth("fetch chat settings")?;
        decode(self.0.get(&self.url("settings"), &[], Auth::Bearer).await?)
    }

    pub async fn update_settings(&self, settings: &ChatSettings) -> Result<()> {
        if !ChatSettings::MIN_FOLLOWER_MINUTES.contains(&settings.min_follower_minute) {
            return Err(Error::InvalidArgument(format!(
                "min_follower_minute must be one of {:?}",
                ChatSettings::MIN_FOLLOWER_MINUTES
            )));
        }
        if !ChatSettings::SLOW_MODE_SECONDS.contains(&settings.chat_slow_mode_sec) {
            return Err(Error::InvalidArgument(format!(
                "chat_slow_mode_sec must be one of {:?}",
                ChatSettings::SLOW_MODE_SECONDS
            )));
        }
        self.0.require_oauth("update chat settings")?;
        let body = serde_json::to_value(settings)?;
        self.0.request(Method::PUT, &self.url("settings"), &[], Some(&body), Auth::Bearer).await?;
        Ok(())
    }

    pub async fn blind(
        &self,
        chat_channel_id: &str,
        message_time: i64,
        sender_channel_id: &str,
    ) -> Result<()> {
        self.0.require_oauth("blind a chat message")?;
        let body = json!({
            "chatChannelId": chat_channel_id,
            "messageTime": message_time,
            "senderChannelId": sender_channel_id,
        });
        self.0.post(&self.url("blind-message"), body, Auth::Bearer).await?;
        Ok(())
    }
}
