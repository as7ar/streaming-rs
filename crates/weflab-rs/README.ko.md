# weflab-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/weflab-rs"><img src="https://img.shields.io/crates/v/weflab-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/weflab-rs"><img src="https://img.shields.io/docsrs/weflab-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/ko/platforms/weflab/"><img src="https://img.shields.io/badge/%EA%B0%80%EC%9D%B4%EB%93%9C-%EB%B3%B4%EA%B8%B0-B7410E" alt="가이드"></a>

위플랩 후원 수신. 페이지 키는 비밀번호처럼 관리.

[streaming-rs](https://github.com/mrjimin/streaming-rs)의 일부. 비공식 라이브러리.

```toml
[dependencies]
weflab-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
#[tokio::main]
async fn main() -> weflab_rs::Result<()> {
    let mut weflab = weflab_rs::Weflab::connect("페이지키").await?;
    while let Some(event) = weflab.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```
