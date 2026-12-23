#![doc = include_str!("../README.md")]

use std::time::Duration;

use serde_json::Value;
use streaming_core_rs::socket::{self, Actions, Options, Protocol};
pub use streaming_core_rs::{Connection, Error, Event, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct Donation {
    pub id: String,
    pub nickname: String,
    /// 원본 메시지. 표시용은 [`Donation::display_comment`].
    pub comment: String,
    pub amount: u64,
}

impl Donation {
    /// 영상 후원이면 `"영상후원"`.
    pub fn display_comment(&self) -> &str {
        if self.comment.starts_with("video://") || self.comment.starts_with("[yt:") {
            "영상후원"
        } else {
            &self.comment
        }
    }
}

pub struct Toonation;

impl Toonation {
    /// `key`는 알림창 주소 `https://toon.at/widget/alertbox/<key>`의 마지막 부분.
    /// 비밀번호처럼 관리
    pub async fn connect(key: impl Into<String>) -> Result<Connection<Donation>> {
        Self::connect_with(key, Options::default()).await
    }

    pub async fn connect_with(
        key: impl Into<String>,
        options: Options,
    ) -> Result<Connection<Donation>> {
        let key = key.into();
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(Error::InvalidArgument("invalid alertbox key".into()));
        }
        socket::connect(ToonationProtocol { key }, options).await
    }
}

struct ToonationProtocol {
    key: String,
}

async fn load_payload(key: &str) -> Result<String> {
    let html = reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .timeout(Duration::from_secs(15))
        .build()?
        .get(format!("https://toon.at/widget/alertbox/{key}"))
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    parse_payload(&html).ok_or_else(|| Error::NotFound("alertbox token not found".into()))
}

/// 페이지의 스크립트에는 `\u0022payload\u0022:\u0022...\u0022,` 형태로 포함
fn parse_payload(html: &str) -> Option<String> {
    let patterns = [
        r#""payload"\s*:\s*"([^"]+)""#,
        r#"\\u0022payload\\u0022:\\u0022([^\\"]+)\\u0022"#,
    ];
    let payload = patterns.iter().find_map(|pattern| {
        regex::Regex::new(pattern)
            .ok()?
            .captures(html)?
            .get(1)
            .map(|value| value.as_str())
    })?;
    let safe = payload.chars().all(|c| c.is_ascii_alphanumeric() || "._-=".contains(c));
    (safe && !payload.is_empty()).then(|| payload.to_owned())
}

fn parse_donation(text: &str) -> Result<Option<Donation>> {
    let json: Value = serde_json::from_str(text)?;
    let content = &json["content"];
    let Some(amount) =
        content.get("amount").and_then(|a| a.as_u64().or_else(|| a.as_str()?.parse().ok()))
    else {
        return Ok(None);
    };
    let field = |key: &str| content[key].as_str().unwrap_or_default().to_owned();
    Ok(Some(Donation {
        id: field("account"),
        nickname: field("name"),
        comment: field("message"),
        amount,
    }))
}

impl Protocol for ToonationProtocol {
    type Message = Donation;
    type Command = std::convert::Infallible;

    async fn url(&mut self) -> Result<String> {
        Ok(format!("wss://ws.toon.at/{}", load_payload(&self.key).await?))
    }

    fn on_open(&mut self, actions: &mut Actions<Donation>) {
        actions.ready = true;
    }

    fn on_text(&mut self, text: &str, actions: &mut Actions<Donation>) -> Result<()> {
        if text.starts_with('{') {
            actions.emit.extend(parse_donation(text)?);
        }
        Ok(())
    }

    fn keepalive(&self) -> Option<Duration> {
        Some(Duration::from_secs(12))
    }

    fn ping_payload(&self) -> Vec<u8> {
        b"#ping".to_vec()
    }
}

/// 헤드리스 Chrome으로 후원 페이지를 열어 스트리머 닉네임 조회
#[cfg(feature = "browser")]
pub async fn streamer_nickname(id: &str) -> Result<String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err(Error::InvalidArgument("invalid streamer id".into()));
    }
    let url = format!("https://toon.at/donate/{id}");
    let fail = |e: &dyn std::fmt::Display| Error::Unavailable(format!("browser: {e}"));
    tokio::task::spawn_blocking(move || {
        let browser = headless_chrome::Browser::default().map_err(|e| fail(&e))?;
        let tab = browser.new_tab().map_err(|e| fail(&e))?;
        tab.navigate_to(&url).map_err(|e| fail(&e))?;
        let element = tab
            .wait_for_element_with_custom_timeout(
                "[class*='DisplayCreatorName']",
                Duration::from_secs(5),
            )
            .map_err(|e| fail(&e))?;
        element.get_inner_text().map_err(|e| fail(&e))
    })
    .await
    .map_err(|e| fail(&e))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_payload() {
        let html =
            r#"<script>x("{\u0022payload\u0022:\u0022abc.DEF-1\u0022,\u0022a\u0022:1}")</script>"#;
        assert_eq!(parse_payload(html).as_deref(), Some("abc.DEF-1"));
        assert_eq!(
            parse_payload(r#"<script>{"payload":"abc123","other":1}</script>"#).as_deref(),
            Some("abc123")
        );
        assert_eq!(parse_payload("<html></html>"), None);
    }

    #[test]
    fn sends_expected_ping_payload() {
        assert_eq!(ToonationProtocol { key: "key".into() }.ping_payload(), b"#ping".to_vec());
    }

    #[test]
    fn parses_donations_and_skips_others() {
        let donation = parse_donation(
            r#"{"content":{"account":"a","name":"n","message":"[yt:x]","amount":1000}}"#,
        )
        .unwrap()
        .unwrap();
        assert_eq!((donation.amount, donation.display_comment()), (1000, "영상후원"));
        assert!(parse_donation(r#"{"content":{"text":"hi"}}"#).unwrap().is_none());
        assert!(parse_donation(r#"{"code":1}"#).unwrap().is_none());
    }
}
