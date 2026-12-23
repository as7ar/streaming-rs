---
title: Message delivery
---

# Message delivery

## Under heavy traffic

While a connection stays up, messages arrive in order over TCP, and the library does not drop them. Messages you have not read yet are queued in memory.

A local load test of the shared connection layer (`streaming-core-rs`):

| Case | Messages (about 500 bytes each) | Lost | Loss rate |
| --- | --- | --- | --- |
| Reading as they arrive | 1,000,000 | 0 | 0% |
| Reading only after the server finished sending | 1,000,000 | 0 | 0% |

Throughput while reading live was about 1.4 million messages per second on a 2-core cloud machine. Platform-specific parsing is not included, and real platform servers were not load tested.

Run it yourself:

```bash
LOAD_MESSAGES=1000000 cargo test -p streaming-core-rs --release --test load -- --nocapture
```

## When messages can be missed

| Situation | What happens |
| --- | --- |
| Disconnected, until reconnected | Messages sent in the gap are not replayed |
| Twitch EventSub asks to reconnect | A short gap while subscribing again |
| CIME closes the connection every 2 hours | A short gap while reconnecting |
| Silent network failure on CHZZK chat or SOOP | The library may not notice until the connection reports an error |
| Unreadable message | Skipped and reported as `Event::Error` |
| The platform itself omits messages | Cannot be detected by the library |

## What you can do

- Watch for `Disconnected` and `Connected { reconnect: true }` to know when a gap happened.
- For CHZZK chat, call `request_recent_chats(50)` after reconnecting. It may repeat messages you already have.
- Keep calling `next()`. A slow reader does not lose messages, but memory keeps growing.
