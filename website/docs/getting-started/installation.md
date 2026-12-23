---
title: 설치
---

# 설치

Rust 1.88 이상. 비동기 런타임은 [Tokio](https://tokio.rs).

## 통합 크레이트

```toml title="Cargo.toml"
[dependencies]
streaming-rs = { version = "0.1", features = ["chzzk", "soop"] }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

`features = ["full"]`이면 전체 플랫폼 포함. 기본값은 모두 꺼짐.

## 플랫폼 하나만

```toml title="Cargo.toml"
[dependencies]
soop-rs = "0.1"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

이 문서의 예제는 통합 크레이트의 경로(`streaming_rs::soop`) 기준. 단독 크레이트는 `soop_rs`.
