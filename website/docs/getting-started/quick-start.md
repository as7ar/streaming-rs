---
title: 빠른 시작
---

# 빠른 시작

치지직 채팅은 API 키 없이 읽기 가능. 첫 확인용으로 적합. 채널 ID는 채널 주소의 마지막 부분.

```rust,no_run
use streaming_rs::chzzk::{Chzzk, chat::ChatEvent};
use streaming_rs::Event;

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let chzzk = Chzzk::anonymous()?;
    let mut chat = chzzk.connect_chat("채널ID").await?;

    while let Some(event) = chat.next().await {
        match event {
            Event::Message(ChatEvent::Message(m)) => {
                println!("{}: {}", m.nickname().unwrap_or("익명"), m.content);
            }
            Event::Message(ChatEvent::Donation { amount, .. }) => println!("{amount}치즈 후원"),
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

## 여러 플랫폼 함께 받기

연결마다 task 하나.

```rust,no_run
use streaming_rs::{soop::Soop, twitch::TwitchChat};

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let mut soop = Soop::connect("스트리머ID").await?;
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
