# cime-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/cime-rs"><img src="https://img.shields.io/crates/v/cime-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/cime-rs"><img src="https://img.shields.io/docsrs/cime-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/platforms/cime/"><img src="https://img.shields.io/badge/Guide-read-B7410E" alt="Guide"></a>

Receives CIME chat, donations and subscriptions.

Part of [streaming-rs](https://github.com/mrjimin/streaming-rs). Unofficial library.

```toml
[dependencies]
cime-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
use cime_rs::{Cime, Event};

#[tokio::main]
async fn main() -> cime_rs::Result<()> {
    let mut connection = Cime::builder("access_token", "refresh_token")
        .credentials("client_id", "client_secret")
        .on_tokens(|_tokens| { /* save _tokens.access, _tokens.refresh */ })
        .connect()
        .await?;

    while let Some(event) = connection.next().await {
        if let Event::Message(message) = event {
            println!("{message:?}");
        }
    }
    Ok(())
}
```

Needs an access token, refresh token, Client ID and Client Secret. A refresh token works only once, so store the new pair in `on_tokens`.
