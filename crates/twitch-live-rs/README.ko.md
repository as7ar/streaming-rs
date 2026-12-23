# twitch-live-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/twitch-live-rs"><img src="https://img.shields.io/crates/v/twitch-live-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/twitch-live-rs"><img src="https://img.shields.io/docsrs/twitch-live-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/ko/platforms/twitch/"><img src="https://img.shields.io/badge/%EA%B0%80%EC%9D%B4%EB%93%9C-%EB%B3%B4%EA%B8%B0-B7410E" alt="가이드"></a>

Twitch 채팅(IRC), EventSub, Helix 클라이언트.

[streaming-rs](https://github.com/mrjimin/streaming-rs)의 일부. 비공식 라이브러리.

```toml
[dependencies]
twitch-live-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
#[tokio::main]
async fn main() -> twitch_live_rs::Result<()> {
    let mut chat = twitch_live_rs::TwitchChat::connect("채널이름").await?;
    while let Some(event) = chat.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```

구독, 비트, 채널 포인트는 Client ID와 토큰 필요.

```rust,no_run
use twitch_live_rs::{Helix, SubscriptionKind, TwitchEvents};

# async fn run() -> twitch_live_rs::Result<()> {
let helix = Helix::new("client_id", "access_token")?;
let me = helix.user_by_login("채널이름").await?;
let kinds = [SubscriptionKind::Subscribe, SubscriptionKind::Resubscribe, SubscriptionKind::Gift];
let mut events = TwitchEvents::connect(helix, me.id, &kinds).await?;
while let Some(event) = events.next().await {
    println!("{event:?}");
}
# Ok(())
# }
```
