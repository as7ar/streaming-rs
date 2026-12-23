# cime-rs

CIME 채팅, 후원, 구독 이벤트를 수신하는 비공식 클라이언트입니다.

```rust,no_run
use cime_rs::{Cime, Event};

#[tokio::main]
async fn main() -> cime_rs::Result<()> {
    let mut connection = Cime::builder("access_token", "refresh_token")
        .credentials("client_id", "client_secret")
        .connect().await?;
    while let Some(event) = connection.next().await {
        match event {
            Event::Message(message) => println!("{message:?}"),
            other => println!("{other:?}"),
        }
    }
    Ok(())
}
```

토큰이 갱신되면 `CimeEvent::TokensRefreshed`로 새 토큰을 전달합니다.
`events`로 구독할 이벤트 종류를 지정할 수 있습니다. 기본값은 CHAT, DONATION, SUBSCRIPTION입니다.
