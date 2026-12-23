//! streaming-rs 크레이트들이 함께 쓰는 연결, 이벤트, 오류.

mod connection;
mod error;
pub mod socket;

pub use connection::{Connection, Context, Control, Event};
pub use error::{Error, Result};
