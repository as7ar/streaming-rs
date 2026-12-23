---
title: YouTube
---

# YouTube

[YouTube Data API v3](https://developers.google.com/youtube/v3) 키와 라이브 영상 ID 필요.

```rust,no_run
use streaming_rs::youtube::{YouTube, YouTubeEvent};
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let youtube = YouTube::new("API키")?;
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
- API 할당량 소모. 긴 방송은 Google Cloud 콘솔에서 사용량 확인
