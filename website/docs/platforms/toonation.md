---
title: 투네이션
---

# 투네이션

알림창 주소 `https://toon.at/widget/alertbox/<키>`의 `<키>` 필요.

```rust,no_run
use streaming_rs::toonation::Toonation;
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let mut toonation = Toonation::connect("알림창키").await?;
while let Some(event) = toonation.next().await {
    if let Event::Message(d) = event {
        println!("{} {}원 {}", d.nickname, d.amount, d.display_comment());
    }
}
# Ok(())
# }
```

## 닉네임 조회

`toonation-rs`의 `browser` feature를 켜면 `streamer_nickname(id)` 사용 가능. Chrome 설치 필요.

```toml
toonation-rs = { version = "0.1", features = ["browser"] }
```
