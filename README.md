<p align="center">
  <a href="https://mrjimin.github.io/streaming-rs/"><img src="website/static/img/banner.svg" width="860" alt="streaming-rs"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.ko.md">한국어</a></p>

<p align="center">
  <a href="https://mrjimin.github.io/streaming-rs/"><img src="https://img.shields.io/badge/Docs-streaming--rs-CE422B?logo=readthedocs&logoColor=white" alt="Docs"></a>
  <a href="https://crates.io/crates/streaming-rs"><img src="https://img.shields.io/crates/v/streaming-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
  <a href="https://docs.rs/streaming-rs"><img src="https://img.shields.io/docsrs/streaming-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
  <a href="https://github.com/mrjimin/streaming-rs/actions/workflows/ci.yml"><img src="https://github.com/mrjimin/streaming-rs/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-B7410E" alt="License"></a>
  <img src="https://img.shields.io/badge/Rust-1.88+-1C1512?logo=rust&logoColor=white" alt="Rust 1.88+">
  <img src="https://img.shields.io/badge/Tokio-async-7A2E12" alt="Tokio">
</p>

<p align="center"><b>Live chat and donations from every platform, one way, in Rust</b></p>

## Crates

| Crate | Feature | Contents | Links |
| --- | --- | --- | --- |
| [`chzzk-rs`](https://mrjimin.github.io/streaming-rs/platforms/chzzk/) | `chzzk` | CHZZK chat, sessions, REST, OAuth | [crates.io](https://crates.io/crates/chzzk-rs) · [docs.rs](https://docs.rs/chzzk-rs) |
| [`cime-rs`](https://mrjimin.github.io/streaming-rs/platforms/cime/) | `cime` | CIME chat, donations, subscriptions | [crates.io](https://crates.io/crates/cime-rs) · [docs.rs](https://docs.rs/cime-rs) |
| [`soop-rs`](https://mrjimin.github.io/streaming-rs/platforms/soop/) | `soop` | SOOP chat, balloons | [crates.io](https://crates.io/crates/soop-rs) · [docs.rs](https://docs.rs/soop-rs) |
| [`toonation-rs`](https://mrjimin.github.io/streaming-rs/platforms/toonation/) | `toonation` | Toonation donations | [crates.io](https://crates.io/crates/toonation-rs) · [docs.rs](https://docs.rs/toonation-rs) |
| [`weflab-rs`](https://mrjimin.github.io/streaming-rs/platforms/weflab/) | `weflab` | Weflab donations | [crates.io](https://crates.io/crates/weflab-rs) · [docs.rs](https://docs.rs/weflab-rs) |
| [`youtube-live-rs`](https://mrjimin.github.io/streaming-rs/platforms/youtube/) | `youtube` | Live chat, Super Chat | [crates.io](https://crates.io/crates/youtube-live-rs) · [docs.rs](https://docs.rs/youtube-live-rs) |
| [`twitch-live-rs`](https://mrjimin.github.io/streaming-rs/platforms/twitch/) | `twitch` | Chat, EventSub, Helix | [crates.io](https://crates.io/crates/twitch-live-rs) · [docs.rs](https://docs.rs/twitch-live-rs) |
| [`streaming-rs`](https://mrjimin.github.io/streaming-rs/getting-started/installation/) |  | Everything in one | [crates.io](https://crates.io/crates/streaming-rs) · [docs.rs](https://docs.rs/streaming-rs) |
| [`streaming-core-rs`](https://mrjimin.github.io/streaming-rs/concepts/events/) |  | Reconnection, events, errors | [crates.io](https://crates.io/crates/streaming-core-rs) · [docs.rs](https://docs.rs/streaming-core-rs) |

## Installation

```toml
[dependencies]
streaming-rs = { version = "0.1", features = ["chzzk", "soop"] }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

## Usage

```rust,no_run
use streaming_rs::{Event, soop::Soop};

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let mut soop = Soop::connect("streamer_id").await?;
    while let Some(event) = soop.next().await {
        match event {
            Event::Message(message) => println!("{message:?}"),
            Event::Error(error) => eprintln!("{error}"),
            _ => {}
        }
    }
    Ok(())
}
```

## Reliability

1,000,000 messages in a local load test of the connection layer: none lost. Messages sent while disconnected are not replayed. [Details](https://mrjimin.github.io/streaming-rs/concepts/reliability/)

## Development

```bash
cargo test --workspace --all-features   # also compiles doc examples
cd website && npm ci && npm start       # docs site
bash scripts/publish.sh                 # publish to crates.io
```

## Notice

Unofficial project, not affiliated with any platform. Unofficial APIs may change without notice.

## License

[MIT](LICENSE). Based on [chzzk4k](https://github.com/mrjimin/chzzk4k) and [OnAir](https://github.com/as7ar/OnAir).
