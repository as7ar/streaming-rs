---
title: Error handling
---

# Error handling

All crates share one `Error` type.

```rust no_run
use streaming_rs::{Error, soop::Soop};

#[tokio::main]
async fn main() {
    match Soop::connect("streamer_id").await {
        Ok(_) => println!("connected"),
        Err(Error::NotLive(_)) => println!("not live right now"),
        Err(error) if error.is_fatal() => println!("check your settings: {error}"),
        Err(error) => println!("try again later: {error}"),
    }
}
```

| Error | Meaning |
| --- | --- |
| `NotLive` | Not broadcasting |
| `NotFound` | Channel, video or key not found |
| `NotLoggedIn`, `MissingAuth` | Credentials required |
| `Unauthorized` | Wrong key, token or scope |
| `Rejected` | Refused by the server |
| `Http`, `WebSocket`, `Unavailable` | Network or server problem |
| `Api`, `Json`, `Parse` | Unexpected response |

:::note
Error messages from the library are currently in Korean. Match on the variant, not the text.
:::
