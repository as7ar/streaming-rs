---
title: Platform differences
---

# Platform differences

| Platform | Transport | Needs | Receives | Dead connection check |
| --- | --- | --- | --- | --- |
| CHZZK chat | WebSocket | Channel ID | Chat, donations, subscriptions | No |
| CHZZK sessions | WebSocket | API key or OAuth | Chat, donations, subscriptions | Yes |
| CIME | WebSocket | Tokens, Client ID and Secret | Chat, donations, subscriptions, drops, goods | Yes |
| SOOP | WebSocket | Streamer ID | Chat, balloons | No |
| Toonation | WebSocket | Alertbox key | Donations | Yes |
| Weflab | WebSocket | Page key | Donations | Yes |
| YouTube | HTTP polling | API key, video ID | Chat, Super Chat, Super Sticker | Each request |
| Twitch chat | WebSocket (IRC) | Channel name | Chat | Yes |
| Twitch EventSub | WebSocket | Client ID, token | Bits, subscriptions, channel points | Yes |

- YouTube delivers in batches at the interval the API asks for, so it lags behind the others, and it uses API quota.
- A YouTube connection ends with the broadcast. The others reconnect on their own.

See [Message delivery](../concepts/reliability.md) for what can be missed.
