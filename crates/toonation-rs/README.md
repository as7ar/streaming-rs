# toonation-rs

[English](README.md) · [한국어](README.ko.md)

<a href="https://crates.io/crates/toonation-rs"><img src="https://img.shields.io/crates/v/toonation-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
<a href="https://docs.rs/toonation-rs"><img src="https://img.shields.io/docsrs/toonation-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
<a href="https://mrjimin.github.io/streaming-rs/platforms/toonation/"><img src="https://img.shields.io/badge/Guide-read-B7410E" alt="Guide"></a>

Receives Toonation donations. Treat the alertbox key like a password.

Part of [streaming-rs](https://github.com/mrjimin/streaming-rs). Unofficial library.

```toml
[dependencies]
toonation-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

```rust,no_run
#[tokio::main]
async fn main() -> toonation_rs::Result<()> {
    let mut toonation = toonation_rs::Toonation::connect("alertbox_key").await?;
    while let Some(event) = toonation.next().await {
        println!("{event:?}");
    }
    Ok(())
}
```

Nickname lookup (`streamer_nickname`) needs the `browser` feature.
