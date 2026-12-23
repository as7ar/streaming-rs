---
title: 소개
slug: /intro
---

# streaming-rs

방송 채팅·후원 수신용 Rust 라이브러리 모음. 플랫폼별 크레이트로 분리, 필요한 것만 선택.

| 크레이트 | feature | 받는 것 |
| --- | --- | --- |
| [`chzzk-rs`](platforms/chzzk.md) | `chzzk` | 치지직 채팅, 후원, 구독, REST, OAuth |
| [`cime-rs`](platforms/cime.md) | `cime` | 씨미 채팅, 후원, 구독 |
| [`soop-rs`](platforms/soop.md) | `soop` | SOOP 채팅, 별풍선 |
| [`toonation-rs`](platforms/toonation.md) | `toonation` | 투네이션 후원 |
| [`weflab-rs`](platforms/weflab.md) | `weflab` | 위플랩 후원 |
| [`youtube-live-rs`](platforms/youtube.md) | `youtube` | 라이브 채팅, Super Chat, Super Sticker |
| [`twitch-live-rs`](platforms/twitch.md) | `twitch` | 채팅, 비트, 구독, 채널 포인트 |

`streaming-rs`는 이들을 feature로 묶은 통합 크레이트. `streaming-core-rs`는 재연결·이벤트 담당.

:::note
각 플랫폼과 무관한 비공식 프로젝트. 비공식 API는 예고 없이 변경 가능.
:::
