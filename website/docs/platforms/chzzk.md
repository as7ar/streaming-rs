---
title: 치지직 채팅과 세션
---

# 치지직 채팅과 세션

[chzzk4k](https://github.com/mrjimin/chzzk4k)를 Rust로 옮긴 `chzzk-rs`.

## 채팅

```rust,no_run
use streaming_rs::chzzk::{Chzzk, chat::ChatEvent};
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let chzzk = Chzzk::anonymous()?;
let mut chat = chzzk.connect_chat("채널ID").await?;
chat.request_recent_chats(50).await?;

while let Some(event) = chat.next().await {
    let Event::Message(event) = event else { continue };
    match event {
        ChatEvent::Message(m) => println!("{}", m.content),
        ChatEvent::Donation { message, amount, .. } => println!("{amount}치즈: {}", message.content),
        ChatEvent::Subscription { months, tier_name, .. } => println!("{tier_name} {months}개월"),
        ChatEvent::RecentChats { events, .. } => println!("최근 채팅 {}개", events.len()),
    }
}
# Ok(())
# }
```

채팅을 보내려면 로그인(OAuth 토큰이나 네이버 쿠키)하고 `chat.send("안녕")` 호출.

## 공식 세션

OpenAPI의 세션 이벤트. 재연결 시 구독 복구.

```rust,no_run
use streaming_rs::chzzk::{Chzzk, SessionEventType, SessionType, session::SessionEvent};
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let chzzk = Chzzk::builder()
    .api_key("clientId", "clientSecret")
    .oauth("accessToken", Some("refreshToken".into()))
    .build()?;

let events = [SessionEventType::Chat, SessionEventType::Donation];
let mut session = chzzk.connect_session(SessionType::User, &events).await?;

while let Some(event) = session.next().await {
    if let Event::Message(SessionEvent::Donation(d)) = event {
        println!("{}: {}", d.donator_nickname, d.pay_amount);
    }
}
# Ok(())
# }
```
