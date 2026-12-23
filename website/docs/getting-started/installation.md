---
title: Installation
---

# Installation

Requires Rust 1.88 or later and the [Tokio](https://tokio.rs) runtime.

## Umbrella crate

```toml
[dependencies]
streaming-rs = { version = "0.1", features = ["chzzk", "soop"] }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

`features = ["full"]` enables every platform. Nothing is enabled by default.

## A single platform

```toml
[dependencies]
soop-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

Examples in these docs use umbrella paths (`streaming_rs::soop`). With a standalone crate, use `soop_rs`.
