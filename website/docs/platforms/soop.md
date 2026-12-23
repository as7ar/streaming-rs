---
title: SOOP
---

# SOOP

방송 중인 스트리머의 채팅·별풍선 수신. 로그인 불필요.

```rust,no_run
use streaming_rs::soop::{Soop, SoopEvent};
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let mut soop = Soop::builder("스트리머ID").balloon_count(true).connect().await?;

while let Some(event) = soop.next().await {
    match event {
        Event::Message(SoopEvent::Chat(c)) => println!("{}: {}", c.user.nickname, c.message),
        Event::Message(SoopEvent::Donation(d)) => println!("{} {}개", d.donor.nickname, d.amount),
        _ => {}
    }
}
# Ok(())
# }
```

- `amount`는 기본이 원 단위(별풍선 × 100)이고, `balloon_count(true)`면 개수.
- 후원 메시지는 별도 채팅으로 도착. 최대 1초 대기 후 병합
- 방송 중이 아니면 `Error::NotLive`
