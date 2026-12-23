---
title: YouTube
---

# YouTube

You need a [YouTube Data API v3](https://developers.google.com/youtube/v3) key and a live video ID.

```rust no_run
use streaming_rs::youtube::{YouTube, YouTubeEvent};
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let youtube = YouTube::new("api_key")?;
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
- Uses API quota. Check usage in the Google Cloud console for long broadcasts.
