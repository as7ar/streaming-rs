# Examples

[English](README.md) · [한국어](README.ko.md)

Runnable programs for [streaming-rs](../README.md). Run them from the repository root.

| Platform | File | Needs |
| --- | --- | --- |
| CHZZK | [`chzzk.rs`](src/bin/chzzk.rs) | Channel ID |
| SOOP | [`soop.rs`](src/bin/soop.rs) | Streamer ID |
| YouTube | [`youtube.rs`](src/bin/youtube.rs) | Video ID |
| Twitch | [`twitch.rs`](src/bin/twitch.rs) | Channel name |
| Toonation | [`toonation.rs`](src/bin/toonation.rs) | `TOONATION_KEY` |
| Weflab | [`weflab.rs`](src/bin/weflab.rs) | `WEFLAB_KEY` |
| CIME | [`cime.rs`](src/bin/cime.rs) | `CIME_ACCESS_TOKEN`, `CIME_REFRESH_TOKEN`, `CIME_CLIENT_ID`, `CIME_CLIENT_SECRET` |

```bash
cargo run -p stream-example --bin chzzk -- CHANNEL_ID
cargo run -p stream-example --bin soop -- STREAMER_ID
cargo run -p stream-example --bin youtube -- VIDEO_ID
cargo run -p stream-example --bin twitch -- CHANNEL_NAME
TOONATION_KEY=key cargo run -p stream-example --bin toonation
WEFLAB_KEY=key cargo run -p stream-example --bin weflab
CIME_ACCESS_TOKEN=... CIME_REFRESH_TOKEN=... CIME_CLIENT_ID=... CIME_CLIENT_SECRET=... cargo run -p stream-example --bin cime
```

## Output

```text
[채팅] nickname: message
[후원] nickname amount: message
[구독] nickname
```

- Connection changes print as `Connected` and `Disconnected`. Stop with `Ctrl+C`.
- Renewed CIME tokens are saved to `~/.cime-tokens`. Use the new values on the next run.
- Do not put keys or tokens in the code or commit them.