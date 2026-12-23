---
title: 옮겨 오기
---

# 옮겨 오기

## OnAir (Java)

| Java | Rust |
| --- | --- |
| `new SoopBuilder().setID(id).setListener(..).build(false)` | `Soop::connect(id).await?` |
| `new ToonationBuilder().setKey(key).addListener(..).build()` | `Toonation::connect(key).await?` |
| `new WeflabBuilder(key).addListener(..).build()` | `Weflab::connect(key).await?` |
| `new YouTubeBuilder().setApiKey(k).setVideoId(v).build()` | `YouTube::new(k)?.connect(v).await?` |
| `new TwitchBuilder()...build()` | `TwitchChat`, `TwitchEvents`, `Helix` |
| listener의 `onDonation` | `next()`의 `Event::Message` |

Twitch PubSub은 종료, EventSub으로 대체.

## chzzk4k (Kotlin)

| Kotlin | Rust |
| --- | --- |
| `Chzzk { apiKey(..) }` | `Chzzk::builder().api_key(..).build()?` |
| `chzzk.channels.get(id)` | `chzzk.channels().get(id).await?` |
| `chzzk.chatSocket(id).connect()` | `chzzk.connect_chat(id).await?` |
| `chzzk.sessionSocket()` | `chzzk.connect_session(kind, &events).await?` |
| `chat.events.collect` | `while let Some(event) = chat.next().await` |

`async` 모듈(Java용)은 미포함.
