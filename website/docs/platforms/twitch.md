---
title: Twitch
---

# Twitch

## 채팅

읽기는 로그인 없이 가능.

```rust no_run
use streaming_rs::twitch::TwitchChat;
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let mut chat = TwitchChat::connect("channel").await?;
while let Some(event) = chat.next().await {
    if let Event::Message(m) = event {
        println!("{}: {}", m.display_name, m.text);
    }
}
# Ok(())
# }
```

보내려면 `chat:read`, `chat:edit` 권한 토큰으로 `connect_as` 후 `chat.command("안녕".into())` 호출.

## 이벤트 (EventSub)

| 종류 | 권한 |
| --- | --- |
| `Cheer` | `bits:read` |
| `Subscribe`, `Resubscribe`, `Gift` | `channel:read:subscriptions` |
| `Redemption` | `channel:read:redemptions` |

```rust no_run
use streaming_rs::twitch::{Helix, SubscriptionKind, TwitchEvents};

# async fn run() -> streaming_rs::Result<()> {
let helix = Helix::new("client_id", "access_token")?;
let me = helix.user_by_login("channel").await?;
println!("팔로워 {}", helix.follower_total(&me.id).await?);

let kinds = [SubscriptionKind::Cheer, SubscriptionKind::Resubscribe];
let mut events = TwitchEvents::connect(helix, me.id, &kinds).await?;
while let Some(event) = events.next().await {
    println!("{event:?}");
}
# Ok(())
# }
```

:::note
`Subscribe`에는 재구독 미포함. `Resubscribe`는 시청자가 채팅에 공유한 경우만 수신.
:::
