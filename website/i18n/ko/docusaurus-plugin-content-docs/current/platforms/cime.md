---
title: 씨미 (CIME)
---

# 씨미 (CIME)

공식 [CIME Open API](https://developers.ci.me/docs/overview)로 채팅, 후원, 구독 수신.

## 준비

1. [씨미 Developers](https://developers.ci.me)에 앱 등록 후 Client ID, Client Secret 발급.
2. OAuth 로그인으로 액세스 토큰, 리프레시 토큰 발급. 로그인 과정은 라이브러리에 미포함.

| 구독 종류 | 권한 |
| --- | --- |
| `chat` | `READ:LIVE_CHAT` |
| `donation` | `READ:DONATION` |
| `subscription` | `READ:SUBSCRIPTION` |

## 연결

```rust no_run
use streaming_rs::cime::{Cime, CimeEvent};
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let mut cime = Cime::builder("access_token", "refresh_token")
    .credentials("client_id", "client_secret")
    .on_tokens(|tokens| {
        // tokens.access, tokens.refresh 저장
        let _ = tokens;
    })
    .connect()
    .await?;

while let Some(event) = cime.next().await {
    match event {
        Event::Message(CimeEvent::Chat { nickname, message, .. }) => println!("{nickname}: {message}"),
        Event::Message(CimeEvent::Donation { nickname, amount, .. }) => println!("{nickname} {amount}"),
        Event::Error(error) => eprintln!("{error}"),
        _ => {}
    }
}
# Ok(())
# }
```

## 이벤트

| `CimeEvent` | 시점 |
| --- | --- |
| `Chat` | 채팅 |
| `Donation` | 후원. `donation_type`은 `CHAT`, `VIDEO`, `CHEERING` |
| `Subscription` | 구독 |
| `Drops` | 드롭스 추첨 완료 (`chat`에 포함) |
| `GoodsPurchase` | 굿즈 구매 (`chat`에 포함) |
| `TokensRefreshed` | 토큰 갱신 |

`.events(["chat"])`으로 구독 종류 선택.

:::warning
리프레시 토큰은 한 번만 사용 가능. `on_tokens`에서 새 토큰을 저장하지 않으면 다시 로그인 필요.
:::

- 서버가 연결을 2시간마다 종료. 라이브러리가 재연결하며 짧은 공백 발생.
- 익명 후원, 구매는 닉네임과 ID가 빈 문자열.
