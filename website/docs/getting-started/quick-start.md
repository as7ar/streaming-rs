---
title: Quick start
---

# Quick start

CHZZK chat can be read without an API key, which makes it a good first test. The channel ID is the last part of the channel URL.

```rust no_run
use streaming_rs::chzzk::{Chzzk, chat::ChatEvent};
use streaming_rs::Event;

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let chzzk = Chzzk::anonymous()?;
    let mut chat = chzzk.connect_chat("channel_id").await?;

    while let Some(event) = chat.next().await {
        match event {
            Event::Message(ChatEvent::Message(m)) => {
                println!("{}: {}", m.nickname().unwrap_or("anonymous"), m.content);
            }
            Event::Message(ChatEvent::Donation { amount, .. }) => println!("donated {amount}"),
            Event::Error(error) => eprintln!("{error}"),
            _ => {}
        }
    }
    Ok(())
}
```

```bash
cargo run
```

## Several platforms at once

Use one task per connection, or `select!`.

```rust no_run
use streaming_rs::{soop::Soop, twitch::TwitchChat};

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let mut soop = Soop::connect("streamer_id").await?;
    let mut twitch = TwitchChat::connect("channel").await?;

    loop {
        tokio::select! {
            Some(event) = soop.next() => println!("soop: {event:?}"),
            Some(event) = twitch.next() => println!("twitch: {event:?}"),
            else => break,
        }
    }
    Ok(())
}
```
