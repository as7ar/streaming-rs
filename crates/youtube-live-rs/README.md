# youtube-live-rs

**English** · [한국어](README.ko.md)

<a href="https://crates.io/crates/youtube-live-rs"><img src="https://img.shields.io/crates/v/youtube-live-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/youtube-live-rs"><img src="https://img.shields.io/docsrs/youtube-live-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/platforms/youtube/"><img src="https://img.shields.io/badge/Guide-read-B7410E" alt="Guide"></a>

Receives YouTube live chat, Super Chat, Super Sticker and membership events via unofficial InnerTube endpoints. No API key required.

Part of [streaming-rs](https://github.com/mrjimin/streaming-rs). Unofficial library.

```toml
[dependencies]
youtube-live-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
#[tokio::main]
async fn main() -> youtube_live_rs::Result<()> {
    let youtube = youtube_live_rs::YouTube::new()?;
    let mut chat = youtube.connect("video_id").await?;
    while let Some(event) = chat.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```
