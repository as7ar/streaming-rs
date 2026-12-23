<p align="center">
  <a href="https://mrjimin.github.io/streaming-rs/ko/"><img src="website/static/img/banner.svg" width="860" alt="streaming-rs"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.ko.md">한국어</a></p>

<p align="center">
  <a href="https://mrjimin.github.io/streaming-rs/ko/"><img src="https://img.shields.io/badge/Docs-streaming--rs-CE422B?logo=readthedocs&logoColor=white" alt="문서"></a>
  <a href="https://crates.io/crates/streaming-rs"><img src="https://img.shields.io/crates/v/streaming-rs?color=CE422B&logo=rust&logoColor=white" alt="crates.io"></a>
  <a href="https://docs.rs/streaming-rs"><img src="https://img.shields.io/docsrs/streaming-rs?label=docs.rs&logo=docsdotrs&logoColor=white" alt="docs.rs"></a>
  <a href="https://github.com/mrjimin/streaming-rs/actions/workflows/ci.yml"><img src="https://github.com/mrjimin/streaming-rs/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-B7410E" alt="License"></a>
  <img src="https://img.shields.io/badge/Rust-1.88+-1C1512?logo=rust&logoColor=white" alt="Rust 1.88+">
  <img src="https://img.shields.io/badge/Tokio-async-7A2E12" alt="Tokio">
</p>

<p align="center"><b>방송 채팅·후원을 하나의 방식으로 받는 Rust 라이브러리</b></p>

## 크레이트

| 크레이트 | feature | 내용 | 바로가기 |
| --- | --- | --- | --- |
| [`chzzk-rs`](https://mrjimin.github.io/streaming-rs/ko/platforms/chzzk/) | `chzzk` | 치지직 채팅, 세션, REST, OAuth | [crates.io](https://crates.io/crates/chzzk-rs) · [docs.rs](https://docs.rs/chzzk-rs) |
| [`cime-rs`](https://mrjimin.github.io/streaming-rs/ko/platforms/cime/) | `cime` | 씨미 채팅, 후원, 구독 | [crates.io](https://crates.io/crates/cime-rs) · [docs.rs](https://docs.rs/cime-rs) |
| [`soop-rs`](https://mrjimin.github.io/streaming-rs/ko/platforms/soop/) | `soop` | SOOP 채팅, 별풍선 | [crates.io](https://crates.io/crates/soop-rs) · [docs.rs](https://docs.rs/soop-rs) |
| [`toonation-rs`](https://mrjimin.github.io/streaming-rs/ko/platforms/toonation/) | `toonation` | 투네이션 후원 | [crates.io](https://crates.io/crates/toonation-rs) · [docs.rs](https://docs.rs/toonation-rs) |
| [`weflab-rs`](https://mrjimin.github.io/streaming-rs/ko/platforms/weflab/) | `weflab` | 위플랩 후원 | [crates.io](https://crates.io/crates/weflab-rs) · [docs.rs](https://docs.rs/weflab-rs) |
| [`youtube-live-rs`](https://mrjimin.github.io/streaming-rs/ko/platforms/youtube/) | `youtube` | 라이브 채팅, Super Chat | [crates.io](https://crates.io/crates/youtube-live-rs) · [docs.rs](https://docs.rs/youtube-live-rs) |
| [`twitch-live-rs`](https://mrjimin.github.io/streaming-rs/ko/platforms/twitch/) | `twitch` | 채팅, EventSub, Helix | [crates.io](https://crates.io/crates/twitch-live-rs) · [docs.rs](https://docs.rs/twitch-live-rs) |
| [`streaming-rs`](https://mrjimin.github.io/streaming-rs/ko/getting-started/installation/) |  | 전체 통합 | [crates.io](https://crates.io/crates/streaming-rs) · [docs.rs](https://docs.rs/streaming-rs) |
| [`streaming-core-rs`](https://mrjimin.github.io/streaming-rs/ko/concepts/events/) |  | 재연결, 이벤트, 오류 | [crates.io](https://crates.io/crates/streaming-core-rs) · [docs.rs](https://docs.rs/streaming-core-rs) |

## 설치

```toml
[dependencies]
streaming-rs = { version = "0.1", features = ["chzzk", "soop"] }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

## 사용

```rust,no_run
use streaming_rs::{Event, soop::Soop};

#[tokio::main]
async fn main() -> streaming_rs::Result<()> {
    let mut soop = Soop::connect("streamer_id").await?;
    while let Some(event) = soop.next().await {
        match event {
            Event::Message(message) => println!("{message:?}"),
            Event::Error(error) => eprintln!("{error}"),
            _ => {}
        }
    }
    Ok(())
}
```

## 안정성

연결 계층 로컬 부하 시험에서 1,000,000개 중 누락 0개. 끊긴 동안의 메시지는 다시 받지 못함. [자세히](https://mrjimin.github.io/streaming-rs/ko/concepts/reliability/)

## 개발

```bash
cargo test --workspace --all-features   # 문서 예제까지 컴파일
cd website && npm ci && npm start       # 문서 사이트
bash scripts/publish.sh                 # crates.io 배포
```

## 안내

각 플랫폼과 무관한 비공식 프로젝트. 비공식 API는 예고 없이 변경 가능.

## 라이선스

[MIT](LICENSE). [chzzk4k](https://github.com/mrjimin/chzzk4k), [OnAir](https://github.com/as7ar/OnAir) 기반.
