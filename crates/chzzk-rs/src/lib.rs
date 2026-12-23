#![cfg_attr(feature = "chat", doc = include_str!("../README.md"))]

#[cfg(feature = "chat")]
pub mod chat;
mod client;
mod http;
pub mod models;
mod services;
#[cfg(feature = "session")]
pub mod session;

pub use client::{Chzzk, ChzzkBuilder};
pub use http::{ApiKey, NaverCookies, OAuthTokens};
pub use services::*;
pub use streaming_core_rs::{Connection, Error, Event, Result};
