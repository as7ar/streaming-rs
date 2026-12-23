---
title: 플랫폼별 차이
---

# 플랫폼별 차이

| 플랫폼 | 방식 | 필요한 것 | 받는 것 | 끊김 자동 감지 |
| --- | --- | --- | --- | --- |
| CHZZK 채팅 | WebSocket | 채널 ID | 채팅, 후원, 구독 | 없음 |
| CHZZK 세션 | WebSocket | API 키 또는 OAuth | 채팅, 후원, 구독 | 있음 |
| 씨미 | WebSocket | 토큰, Client ID와 Secret | 채팅, 후원, 구독, 드롭스, 굿즈 | 있음 |
| SOOP | WebSocket | 스트리머 ID | 채팅, 별풍선 | 없음 |
| 투네이션 | WebSocket | 알림창 키 | 후원 | 있음 |
| 위플랩 | WebSocket | 페이지 키 | 후원 | 있음 |
| YouTube | HTTP 폴링 | API 키, 영상 ID | 채팅, Super Chat, Super Sticker | 요청마다 |
| Twitch 채팅 | WebSocket (IRC) | 채널 이름 | 채팅 | 있음 |
| Twitch EventSub | WebSocket | Client ID, 토큰 | 비트, 구독, 채널 포인트 | 있음 |

- YouTube는 API가 정한 간격마다 묶어서 받으므로 다른 플랫폼보다 늦고, API 할당량을 소모.
- YouTube 연결은 방송과 함께 종료. 나머지는 자동 재연결.

놓칠 수 있는 경우는 [메시지 전달](../concepts/reliability.md) 참고.
