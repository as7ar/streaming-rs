//! 방송 플랫폼 클라이언트 모음. 필요한 플랫폼만 feature로 선택
//!
//! ```toml
//! streaming-rs = { version = "0.1", features = ["chzzk", "soop"] }
//! ```

#[cfg(feature = "cime")]
pub use cime_rs as cime;
#[cfg(feature = "chzzk")]
pub use chzzk_rs as chzzk;
#[cfg(feature = "soop")]
pub use soop_rs as soop;
#[cfg(feature = "toonation")]
pub use toonation_rs as toonation;
#[cfg(feature = "twitch")]
pub use twitch_live_rs as twitch;
#[cfg(feature = "weflab")]
pub use weflab_rs as weflab;
#[cfg(feature = "youtube")]
pub use youtube_live_rs as youtube;

pub use streaming_core_rs::{Connection, Error, Event, Result};
