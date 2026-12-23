---
title: Events and connections
---

# Events and connections

Every live connection returns the same `Event<T>` from `next()`. Only `T` differs per platform.

| Event | When |
| --- | --- |
| `Connected { reconnect }` | Connected or reconnected |
| `Message(T)` | Chat, donation and so on |
| `Error(error)` | One message could not be read, or the connection has a problem |
| `Disconnected { reason, will_reconnect }` | Connection dropped |

`None` from `next()` means the connection has fully ended.

## Reconnection

- `connect` returns after the first connection succeeds, or `Err` if it fails.
- After a drop it retries with doubling delays, from 1 second up to 30 seconds.
- It stops on errors that retrying cannot fix (authentication failure, rejection).
- YouTube uses polling, so the connection ends when the broadcast ends.

## Closing

Call `close().await` or drop the value.

:::warning
Events are queued in memory and never discarded. Keep calling `next()`, and move slow work to another task.
:::
