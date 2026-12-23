# chzzk-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/chzzk-rs"><img src="https://img.shields.io/crates/v/chzzk-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/chzzk-rs"><img src="https://img.shields.io/docsrs/chzzk-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/ko/platforms/chzzk/"><img src="https://img.shields.io/badge/%EA%B0%80%EC%9D%B4%EB%93%9C-%EB%B3%B4%EA%B8%B0-B7410E" alt="가이드"></a>

치지직(CHZZK) REST, OAuth, 채팅, 세션 클라이언트. [chzzk4k](https://github.com/mrjimin/chzzk4k)의 Rust 버전.

[streaming-rs](https://github.com/mrjimin/streaming-rs)의 일부. 비공식 라이브러리.

```toml
[dependencies]
chzzk-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
#[tokio::main]
async fn main() -> chzzk_rs::Result<()> {
    let chzzk = chzzk_rs::Chzzk::anonymous()?;
    let mut chat = chzzk.connect_chat("채널ID").await?;
    while let Some(event) = chat.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```

| feature (기본 켜짐) | 내용 |
| --- | --- |
| `chat` | 실시간 채팅 |
| `session` | 공식 세션 이벤트 |
| `oauth-login` | 로컬 서버를 띄우는 OAuth 로그인 |
