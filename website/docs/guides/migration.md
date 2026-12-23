---
title: Migration
---

# Migration

## OnAir (Java)

| Java | Rust |
| --- | --- |
| `new SoopBuilder().setID(id).setListener(..).build(false)` | `Soop::connect(id).await?` |
| `new ToonationBuilder().setKey(key).addListener(..).build()` | `Toonation::connect(key).await?` |
| `new WeflabBuilder(key).addListener(..).build()` | `Weflab::connect(key).await?` |
| `new YouTubeBuilder().setApiKey(k).setVideoId(v).build()` | `YouTube::new(k)?.connect(v).await?` |
| `new TwitchBuilder()...build()` | `TwitchChat`, `TwitchEvents`, `Helix` |
| `onDonation` on a listener | `Event::Message` from `next()` |

Twitch PubSub was shut down and replaced by EventSub.

## chzzk4k (Kotlin)

| Kotlin | Rust |
| --- | --- |
| `Chzzk { apiKey(..) }` | `Chzzk::builder().api_key(..).build()?` |
| `chzzk.channels.get(id)` | `chzzk.channels().get(id).await?` |
| `chzzk.chatSocket(id).connect()` | `chzzk.connect_chat(id).await?` |
| `chzzk.sessionSocket()` | `chzzk.connect_session(kind, &events).await?` |
| `chat.events.collect` | `while let Some(event) = chat.next().await` |

The `async` module (for Java) is not included.
