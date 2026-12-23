# weflab-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/weflab-rs"><img src="https://img.shields.io/crates/v/weflab-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/weflab-rs"><img src="https://img.shields.io/docsrs/weflab-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/platforms/weflab/"><img src="https://img.shields.io/badge/Guide-read-B7410E" alt="Guide"></a>

Receives Weflab donations. Treat the page key like a password.

Part of [streaming-rs](https://github.com/mrjimin/streaming-rs). Unofficial library.

```toml
[dependencies]
weflab-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
#[tokio::main]
async fn main() -> weflab_rs::Result<()> {
    let mut weflab = weflab_rs::Weflab::connect("page_key").await?;
    while let Some(event) = weflab.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```
