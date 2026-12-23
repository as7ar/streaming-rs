---
title: CHZZK chat and sessions
---

# CHZZK chat and sessions

`chzzk-rs` is a Rust port of [chzzk4k](https://github.com/mrjimin/chzzk4k).

## Chat

```rust no_run
use streaming_rs::chzzk::{Chzzk, chat::ChatEvent};
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let chzzk = Chzzk::anonymous()?;
let mut chat = chzzk.connect_chat("channel_id").await?;
chat.request_recent_chats(50).await?;

while let Some(event) = chat.next().await {
    let Event::Message(event) = event else { continue };
    match event {
        ChatEvent::Message(m) => println!("{}", m.content),
        ChatEvent::Donation { message, amount, .. } => println!("{amount}: {}", message.content),
        ChatEvent::Subscription { months, tier_name, .. } => println!("{tier_name}: {months} months"),
        ChatEvent::RecentChats { events, .. } => println!("{} recent chats", events.len()),
    }
}
# Ok(())
# }
```

To send messages, log in (OAuth token or Naver cookies) and call `chat.send("hello")`.

## Official sessions

Session events from the OpenAPI. Subscriptions are restored after reconnecting.

```rust no_run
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
