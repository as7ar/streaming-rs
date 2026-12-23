---
title: 키 관리
---

# 키 관리

알림창 키, 페이지 키, API 키, 토큰, 쿠키는 비밀번호처럼 관리.

- 코드에 직접 쓰지 않고 환경 변수 사용
- `.env` 파일은 git에서 제외
- 라이브러리는 `Debug` 출력과 HTTP 오류 메시지에서 키를 숨김. 직접 로그를 남길 때는 주의

```rust no_run
let key = std::env::var("TOONATION_KEY").expect("TOONATION_KEY 환경 변수 필요");
```
