---
title: 치지직 REST와 OAuth
---

# 치지직 REST와 OAuth

## 인증

| 방식 | 설정 | 쓸 수 있는 것 |
| --- | --- | --- |
| 없음 | `Chzzk::anonymous()` | 채널·방송 조회, 채팅 읽기 |
| API 키 | `.api_key(id, secret)` | 라이브 목록, 카테고리 검색, 토큰 발급 |
| OAuth | `.oauth(access, refresh)` | 내 채널 관리, 채팅 전송, 세션 |
| 네이버 쿠키 | `.cookies(aut, ses)` | 팔로잉, 추천 채널 |

## 서비스

| 서비스 | 내용 |
| --- | --- |
| `channels()` | 채널, 채팅 규칙, 이모티콘, 팔로워·구독자·관리자 |
| `lives()` | 방송 상태, 라이브 목록, 방송 설정, 스트림 키 |
| `categories()` | 카테고리 검색 |
| `chats()` | 전송, 공지, 채팅 설정, 메시지 숨기기 |
| `restrictions()` | 활동 제한 |
| `sessions()` | 세션 생성과 구독 |
| `users()` | 로그인한 사용자 |
| `oauth()` | 로그인, 토큰 갱신과 폐기 |

```rust,no_run
use streaming_rs::chzzk::Chzzk;

# async fn run() -> streaming_rs::Result<()> {
let chzzk = Chzzk::anonymous()?;
let channel = chzzk.channels().get("채널ID").await?;
let live = chzzk.lives().status("채널ID").await?;
println!("{}: {}", channel.channel_name, live.is_online());
# Ok(())
# }
```

## OAuth 로그인

[치지직 개발자 센터](https://developers.chzzk.naver.com)에 Redirect URL `http://localhost:8080/oauth_callback`을 등록.

```rust,no_run
use streaming_rs::chzzk::Chzzk;

# async fn run() -> streaming_rs::Result<()> {
let chzzk = Chzzk::builder().api_key("clientId", "clientSecret").build()?;
chzzk
    .oauth()
    .login("http://localhost:8080/oauth_callback", |url| println!("여기에서 로그인: {url}"))
    .await?;
let me = chzzk.users().me().await?;
# Ok(())
# }
```

액세스 토큰이 만료되면 자동 갱신. 새 토큰은 `chzzk.oauth_tokens()`로 읽어 저장.
서버에서 콜백을 직접 받는 경우 `authorize_url`, `exchange_code` 사용.
