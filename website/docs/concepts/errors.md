---
title: 오류 처리
---

# 오류 처리

모든 크레이트가 같은 `Error` 사용.

```rust,no_run
use streaming_rs::{Error, soop::Soop};

#[tokio::main]
async fn main() {
    match Soop::connect("스트리머ID").await {
        Ok(_) => println!("연결 성공"),
        Err(Error::NotLive(_)) => println!("방송 중이 아님"),
        Err(error) if error.is_fatal() => println!("설정 확인 필요: {error}"),
        Err(error) => println!("잠시 뒤 재시도: {error}"),
    }
}
```

| 오류 | 뜻 |
| --- | --- |
| `NotLive` | 방송 중이 아님 |
| `NotFound` | 채널, 영상, 키를 찾지 못함 |
| `NotLoggedIn`, `MissingAuth` | 인증 정보가 필요함 |
| `Unauthorized` | 키나 토큰, 권한이 잘못됨 |
| `Rejected` | 서버가 거절함 |
| `Http`, `WebSocket`, `Unavailable` | 네트워크나 서버 문제 |
| `Api`, `Json`, `Parse` | 예상과 다른 응답 |
