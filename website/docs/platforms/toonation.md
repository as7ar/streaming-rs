---
title: Toonation
---

# Toonation

You need `<key>` from the alertbox URL `https://toon.at/widget/alertbox/<key>`.

```rust no_run
use streaming_rs::toonation::Toonation;
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let mut toonation = Toonation::connect("alertbox_key").await?;
while let Some(event) = toonation.next().await {
    if let Event::Message(d) = event {
        println!("{} {} KRW {}", d.nickname, d.amount, d.display_comment());
    }
}
# Ok(())
# }
```

## Nickname lookup

The `browser` feature of `toonation-rs` adds `streamer_nickname(id)`. Chrome must be installed.

```toml
toonation-rs = { version = "0.1", features = ["browser"] }
```
