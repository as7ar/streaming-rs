---
title: Weflab
---

# Weflab

You need `<key>` from `https://weflab.com/page/<key>`.

```rust no_run
use streaming_rs::weflab::Weflab;
use streaming_rs::Event;

# async fn run() -> streaming_rs::Result<()> {
let mut weflab = Weflab::connect("page_key").await?;
println!("{}", weflab.streamer().name);

while let Some(event) = weflab.next().await {
    if let Event::Message(d) = event {
        println!("[{}] {} {}", d.platform, d.user.nickname, d.amount);
    }
}
# Ok(())
# }
```

Test donations have `is_test` set to `true`.
