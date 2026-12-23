# cime-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/cime-rs"><img src="https://img.shields.io/crates/v/cime-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/cime-rs"><img src="https://img.shields.io/docsrs/cime-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/ko/platforms/cime/"><img src="https://img.shields.io/badge/%EA%B0%80%EC%9D%B4%EB%93%9C-%EB%B3%B4%EA%B8%B0-B7410E" alt="가이드"></a>

CIME(씨미) 채팅, 후원, 구독 수신.

[streaming-rs](https://github.com/mrjimin/streaming-rs)의 일부. 비공식 라이브러리.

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

액세스 토큰, 리프레시 토큰, Client ID, Client Secret 필요. 리프레시 토큰은 한 번 쓰면 무효가 되므로 `on_tokens`에서 새 토큰 저장.
