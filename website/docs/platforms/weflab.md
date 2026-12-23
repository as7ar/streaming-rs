---
title: 위플랩
---

# 위플랩

`https://weflab.com/page/<키>`의 `<키>` 필요.

```rust no_run
use streaming_rs::weflab::Weflab;
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let mut weflab = Weflab::connect("페이지키").await?;
println!("{}", weflab.streamer().name);

while let Some(event) = weflab.next().await {
    if let Event::Message(d) = event {
        println!("[{}] {} {}", d.platform, d.user.nickname, d.amount);
    }
}
# Ok(())
# }
```

테스트 후원은 `is_test`가 `true`.
