---
title: CIME
---

# CIME

Chat, donations and subscriptions through the official [CIME Open API](https://developers.ci.me/docs/overview).

## Before you start

1. Register an application at [CIME Developers](https://developers.ci.me) to get a Client ID and Client Secret.
2. Complete the OAuth login to get an access token and a refresh token. This library does not perform the login itself.

| Events | Scope |
| --- | --- |
| `chat` | `READ:LIVE_CHAT` |
| `donation` | `READ:DONATION` |
| `subscription` | `READ:SUBSCRIPTION` |

## Connect

```rust no_run
use streaming_rs::cime::{Cime, CimeEvent};
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let mut cime = Cime::builder("access_token", "refresh_token")
    .credentials("client_id", "client_secret")
    .on_tokens(|tokens| {
        // store tokens.access and tokens.refresh
        let _ = tokens;
    })
    .connect()
    .await?;

while let Some(event) = cime.next().await {
    match event {
        Event::Message(CimeEvent::Chat { nickname, message, .. }) => println!("{nickname}: {message}"),
        Event::Message(CimeEvent::Donation { nickname, amount, .. }) => println!("{nickname} {amount}"),
        Event::Error(error) => eprintln!("{error}"),
        _ => {}
    }
}
# Ok(())
# }
```

## Events

| `CimeEvent` | When |
| --- | --- |
| `Chat` | A chat message |
| `Donation` | A donation. `donation_type` is `CHAT`, `VIDEO` or `CHEERING` |
| `Subscription` | A subscription |
| `Drops` | A drop draw finished (comes with `chat`) |
| `GoodsPurchase` | A goods purchase (comes with `chat`) |
| `TokensRefreshed` | Tokens were renewed |

Use `.events(["chat"])` to pick what to subscribe to.

:::warning
A refresh token works only once. Save the new pair in `on_tokens`, or you will have to log in again.
:::

- The server closes each connection after 2 hours. The library reconnects, with a short gap.
- Nickname and ID are empty for anonymous donations and purchases.
