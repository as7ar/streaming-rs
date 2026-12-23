---
title: YouTube
---

# YouTube

라이브 영상 ID만 필요. 비공식 InnerTube 엔드포인트를 사용하므로 사전 예고 없이 변경될 수 있음.

```rust no_run
use streaming_rs::youtube::{YouTube, YouTubeEvent};
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let youtube = YouTube::new()?;
let info = youtube.channel_info("영상ID").await?;
println!("{}", info.name);

let mut chat = youtube.connect("영상ID").await?;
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

- 연결 전의 메시지는 건너뜀. 받으려면 `connect_with("영상ID", true)`
- 비공식 InnerTube 엔드포인트를 사용하므로 예고 없이 변경될 수 있음.
