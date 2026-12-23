---
title: YouTube
---

# YouTube

Only a live video ID is needed. Uses unofficial InnerTube endpoints, which may change without notice.

```rust no_run
use streaming_rs::youtube::{YouTube, YouTubeEvent};
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let youtube = YouTube::new()?;
let info = youtube.channel_info("video_id").await?;
println!("{}", info.name);

let mut chat = youtube.connect("video_id").await?;
while let Some(event) = chat.next().await {
    match event {
        Event::Message(YouTubeEvent::Chat { message, text }) => {
            println!("{}: {text}", message.author.name);
        }
        Event::Message(YouTubeEvent::SuperChat { amount, comment, .. }) => {
            println!("{amount} {comment}");
        }
        _ => {}
    }
}
# Ok(())
# }
```

- Messages sent before connecting are skipped. Use `connect_with("video_id", true)` to receive them.
- Uses unofficial InnerTube endpoints, which may change without notice.
