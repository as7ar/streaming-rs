# toonation-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/toonation-rs"><img src="https://img.shields.io/crates/v/toonation-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/toonation-rs"><img src="https://img.shields.io/docsrs/toonation-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/ko/platforms/toonation/"><img src="https://img.shields.io/badge/%EA%B0%80%EC%9D%B4%EB%93%9C-%EB%B3%B4%EA%B8%B0-B7410E" alt="가이드"></a>

투네이션 후원 수신. 알림창 키는 비밀번호처럼 관리.

[streaming-rs](https://github.com/mrjimin/streaming-rs)의 일부. 비공식 라이브러리.

```toml
[dependencies]
toonation-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
#[tokio::main]
async fn main() -> toonation_rs::Result<()> {
    let mut toonation = toonation_rs::Toonation::connect("알림창키").await?;
    while let Some(event) = toonation.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```

닉네임 조회(`streamer_nickname`)는 `browser` feature 필요.
