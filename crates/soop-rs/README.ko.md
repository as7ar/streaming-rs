# soop-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/soop-rs"><img src="https://img.shields.io/crates/v/soop-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/soop-rs"><img src="https://img.shields.io/docsrs/soop-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/ko/platforms/soop/"><img src="https://img.shields.io/badge/%EA%B0%80%EC%9D%B4%EB%93%9C-%EB%B3%B4%EA%B8%B0-B7410E" alt="가이드"></a>

SOOP(숲) 채팅, 별풍선 후원 수신.

[streaming-rs](https://github.com/mrjimin/streaming-rs)의 일부. 비공식 라이브러리.

```toml
[dependencies]
soop-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
#[tokio::main]
async fn main() -> soop_rs::Result<()> {
    let mut soop = soop_rs::Soop::connect("streamer_id").await?;
    while let Some(event) = soop.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```
