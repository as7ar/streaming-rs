# twitch-live-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/twitch-live-rs"><img src="https://img.shields.io/crates/v/twitch-live-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/twitch-live-rs"><img src="https://img.shields.io/docsrs/twitch-live-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/platforms/twitch/"><img src="https://img.shields.io/badge/Guide-read-B7410E" alt="Guide"></a>

Twitch chat (IRC), EventSub and Helix client.

Part of [streaming-rs](https://github.com/mrjimin/streaming-rs). Unofficial library.

```toml
[dependencies]
twitch-live-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
#[tokio::main]
async fn main() -> twitch_live_rs::Result<()> {
    let mut chat = twitch_live_rs::TwitchChat::connect("channel").await?;
    while let Some(event) = chat.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```

Subscriptions, bits and channel points need a Client ID and token.

```rust,no_run
use twitch_live_rs::{Helix, SubscriptionKind, TwitchEvents};

# async fn run() -> twitch_live_rs::Result<()> {
let helix = Helix::new("client_id", "access_token")?;
let me = helix.user_by_login("channel").await?;
let kinds = [SubscriptionKind::Subscribe, SubscriptionKind::Resubscribe, SubscriptionKind::Gift];
let mut events = TwitchEvents::connect(helix, me.id, &kinds).await?;
while let Some(event) = events.next().await {
    println!("{event:?}");
}
# Ok(())
# }
```
