# youtube-live-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/youtube-live-rs"><img src="https://img.shields.io/crates/v/youtube-live-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/youtube-live-rs"><img src="https://img.shields.io/docsrs/youtube-live-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/ko/platforms/youtube/"><img src="https://img.shields.io/badge/%EA%B0%80%EC%9D%B4%EB%93%9C-%EB%B3%B4%EA%B8%B0-B7410E" alt="가이드"></a>

YouTube 라이브 채팅, Super Chat, Super Sticker 수신. Data API 키와 할당량 필요.

[streaming-rs](https://github.com/mrjimin/streaming-rs)의 일부. 비공식 라이브러리.

```toml
[dependencies]
youtube-live-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
#[tokio::main]
async fn main() -> youtube_live_rs::Result<()> {
    let youtube = youtube_live_rs::YouTube::new("API키")?;
    let mut chat = youtube.connect("영상ID").await?;
    while let Some(event) = chat.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```
