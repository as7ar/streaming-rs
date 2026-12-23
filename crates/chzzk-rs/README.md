# chzzk-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/chzzk-rs"><img src="https://img.shields.io/crates/v/chzzk-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/chzzk-rs"><img src="https://img.shields.io/docsrs/chzzk-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/platforms/chzzk/"><img src="https://img.shields.io/badge/Guide-read-B7410E" alt="Guide"></a>

CHZZK REST, OAuth, chat and session client. A Rust port of [chzzk4k](https://github.com/mrjimin/chzzk4k).

Part of [streaming-rs](https://github.com/mrjimin/streaming-rs). Unofficial library.

```toml
[dependencies]
chzzk-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
#[tokio::main]
async fn main() -> chzzk_rs::Result<()> {
    let chzzk = chzzk_rs::Chzzk::anonymous()?;
    let mut chat = chzzk.connect_chat("channel_id").await?;
    while let Some(event) = chat.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```

| Feature (on by default) | Contents |
| --- | --- |
| `chat` | Live chat |
| `session` | Official session events |
| `oauth-login` | OAuth login through a local server |
