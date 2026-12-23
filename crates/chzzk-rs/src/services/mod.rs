mod channels;
mod chats;
mod lives;
mod oauth;
mod others;

pub use channels::Channels;
pub use chats::Chats;
pub use lives::{LiveSettingUpdate, Lives};
pub use oauth::{OAuth, TokenType};
pub use others::SessionEventType;
pub use others::{
    Categories, Restrictions, SessionInfo, SessionType, Sessions, SubscribedEvent, Users,
};

use crate::{Error, Result};

fn require_size(size: u32, max: u32) -> Result<()> {
    if !(1..=max).contains(&size) {
        return Err(Error::InvalidArgument(format!("size must be in 1..={max}: {size}")));
    }
    Ok(())
}

/// ID가 경로를 바꾸지 못하게 검사
fn path_id(id: &str) -> Result<&str> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return Err(Error::InvalidArgument(format!("invalid id: {id}")));
    }
    Ok(id)
}
