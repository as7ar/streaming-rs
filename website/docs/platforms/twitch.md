---
title: Twitch
---

# Twitch

## Chat

Reading needs no login.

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

To send, use `connect_as` with a token that has `chat:read` and `chat:edit`, then `chat.command("hello".into())`.

## Events (EventSub)

| Kind | Scope |
| --- | --- |
| `Cheer` | `bits:read` |
| `Subscribe`, `Resubscribe`, `Gift` | `channel:read:subscriptions` |
| `Redemption` | `channel:read:redemptions` |

```rust no_run
use streaming_rs::twitch::{Helix, SubscriptionKind, TwitchEvents};

# async fn run() -> streaming_rs::Result<()> {
let helix = Helix::new("client_id", "access_token")?;
let me = helix.user_by_login("channel").await?;
println!("followers {}", helix.follower_total(&me.id).await?);

let kinds = [SubscriptionKind::Cheer, SubscriptionKind::Resubscribe];
let mut events = TwitchEvents::connect(helix, me.id, &kinds).await?;
while let Some(event) = events.next().await {
    println!("{event:?}");
}
# Ok(())
# }
```

:::note
`Subscribe` excludes resubscriptions. `Resubscribe` arrives only when a viewer shares it in chat.
:::
