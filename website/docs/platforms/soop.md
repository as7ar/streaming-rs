---
title: SOOP
---

# SOOP

Chat and balloons from a live streamer. No login needed.

```rust no_run
use streaming_rs::soop::{Soop, SoopEvent};
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let mut soop = Soop::builder("streamer_id").balloon_count(true).connect().await?;

while let Some(event) = soop.next().await {
    match event {
        Event::Message(SoopEvent::Chat(c)) => println!("{}: {}", c.user.nickname, c.message),
        Event::Message(SoopEvent::Donation(d)) => println!("{} {}", d.donor.nickname, d.amount),
        _ => {}
    }
}
# Ok(())
# }
```

- `amount` is in KRW (balloons × 100) by default, or a balloon count with `balloon_count(true)`.
- The donation message arrives as a separate chat. The library waits up to 1 second to merge it.
- Returns `Error::NotLive` when the streamer is offline.
