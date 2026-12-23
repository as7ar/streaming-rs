---
title: CHZZK REST and OAuth
---

# CHZZK REST and OAuth

## Authentication

| Method | Setup | Gives access to |
| --- | --- | --- |
| None | `Chzzk::anonymous()` | Channel and live lookup, reading chat |
| API key | `.api_key(id, secret)` | Live list, category search, token issuing |
| OAuth | `.oauth(access, refresh)` | Managing your channel, sending chat, sessions |
| Naver cookies | `.cookies(aut, ses)` | Followings, recommendations |

## Services

| Service | Contents |
| --- | --- |
| `channels()` | Channels, chat rules, emojis, followers, subscribers, managers |
| `lives()` | Live status, live list, broadcast settings, stream key |
| `categories()` | Category search |
| `chats()` | Send, notice, chat settings, hide messages |
| `restrictions()` | Activity restrictions |
| `sessions()` | Session creation and subscriptions |
| `users()` | Logged-in user |
| `oauth()` | Login, token refresh and revoke |

```rust no_run
use streaming_rs::chzzk::Chzzk;

# async fn run() -> streaming_rs::Result<()> {
let chzzk = Chzzk::anonymous()?;
let channel = chzzk.channels().get("channel_id").await?;
let live = chzzk.lives().status("channel_id").await?;
println!("{}: {}", channel.channel_name, live.is_online());
# Ok(())
# }
```

## OAuth login

Register the Redirect URL `http://localhost:8080/oauth_callback` at the [CHZZK developer center](https://developers.chzzk.naver.com).

```rust no_run
use streaming_rs::chzzk::Chzzk;

# async fn run() -> streaming_rs::Result<()> {
let chzzk = Chzzk::builder().api_key("clientId", "clientSecret").build()?;
chzzk
    .oauth()
    .login("http://localhost:8080/oauth_callback", |url| println!("log in here: {url}"))
    .await?;
let me = chzzk.users().me().await?;
# Ok(())
# }
```

Expired access tokens are refreshed automatically. Read the new ones with `chzzk.oauth_tokens()` and store them.
If your server receives the callback itself, use `authorize_url` and `exchange_code`.
