---
title: Introduction
slug: /intro
---

# streaming-rs

Rust libraries for receiving live chat and donations from streaming platforms. Each platform is its own crate, so you take only what you need.

| Crate | Feature | Receives |
| --- | --- | --- |
| [`chzzk-rs`](platforms/chzzk.md) | `chzzk` | CHZZK chat, donations, subscriptions, REST, OAuth |
| [`cime-rs`](platforms/cime.md) | `cime` | CIME chat, donations, subscriptions |
| [`soop-rs`](platforms/soop.md) | `soop` | SOOP chat, balloons |
| [`toonation-rs`](platforms/toonation.md) | `toonation` | Toonation donations |
| [`weflab-rs`](platforms/weflab.md) | `weflab` | Weflab donations |
| [`youtube-live-rs`](platforms/youtube.md) | `youtube` | Live chat, Super Chat, Super Sticker |
| [`twitch-live-rs`](platforms/twitch.md) | `twitch` | Chat, bits, subscriptions, channel points |

`streaming-rs` bundles them behind features. `streaming-core-rs` handles reconnection and events.

:::note
Unofficial project, not affiliated with any platform. Unofficial APIs may change without notice.
:::
