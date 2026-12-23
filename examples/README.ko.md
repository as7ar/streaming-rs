# 예제

[English](README.md) · [한국어](README.ko.md)

[streaming-rs](../README.ko.md) 실행 예제. 저장소 루트에서 실행.

| 플랫폼 | 파일 | 필요한 값 |
| --- | --- | --- |
| CHZZK | [`chzzk.rs`](src/bin/chzzk.rs) | 채널 ID |
| SOOP | [`soop.rs`](src/bin/soop.rs) | 스트리머 ID |
| YouTube | [`youtube.rs`](src/bin/youtube.rs) | 영상 ID |
| Twitch | [`twitch.rs`](src/bin/twitch.rs) | 채널 이름 |
| 투네이션 | [`toonation.rs`](src/bin/toonation.rs) | `TOONATION_KEY` |
| 위플랩 | [`weflab.rs`](src/bin/weflab.rs) | `WEFLAB_KEY` |
| 씨미 | [`cime.rs`](src/bin/cime.rs) | `CIME_ACCESS_TOKEN`, `CIME_REFRESH_TOKEN`, `CIME_CLIENT_ID`, `CIME_CLIENT_SECRET` |

```bash
cargo run -p stream-example --bin chzzk -- 채널ID
cargo run -p stream-example --bin soop -- 스트리머ID
cargo run -p stream-example --bin youtube -- 영상ID
cargo run -p stream-example --bin twitch -- 채널이름
TOONATION_KEY=key cargo run -p stream-example --bin toonation
WEFLAB_KEY=key cargo run -p stream-example --bin weflab
CIME_ACCESS_TOKEN=... CIME_REFRESH_TOKEN=... CIME_CLIENT_ID=... CIME_CLIENT_SECRET=... cargo run -p stream-example --bin cime
```

## 출력

```text
[채팅] 닉네임: 메시지
[후원] 닉네임 금액: 메시지
[구독] 닉네임
```

- 연결 상태는 `Connected`, `Disconnected`로 출력. 종료는 `Ctrl+C`.
- 씨미 토큰이 갱신되면 `~/.cime-tokens`에 저장. 다음 실행에는 새 값 사용.
- 키와 토큰은 코드에 적거나 커밋하지 말 것.