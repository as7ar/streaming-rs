---
title: 배포
---

# 배포

## 준비 (한 번만)

1. [crates.io](https://crates.io)에 GitHub로 로그인, 이메일 인증
2. API 토큰 생성. 권한: `publish-new`, `publish-update`
3. `Cargo.toml`의 `repository`가 실제 GitHub 주소와 같은지 확인

## 한 번에 배포

```bash
cargo login
bash scripts/publish.sh
```

Windows에서는 Git Bash로 실행. 의존 순서대로 업로드, 올라간 버전은 건너뜀.

crates.io는 새 크레이트를 5개까지 즉시, 이후 10분에 1개 허용. 첫 배포는 약 30분. 중단되면 재실행.

## 태그로 배포

저장소 Settings → Secrets and variables → Actions에 `CARGO_REGISTRY_TOKEN` 등록 후:

```bash
git tag v0.1.0
git push origin v0.1.0
```

## 다음 버전

`Cargo.toml`의 `[workspace.package]`와 `[workspace.dependencies]` 버전을 함께 올림. 배포한 버전은 덮어쓰기·삭제 불가.

## 문서 사이트

저장소 Settings → Pages → Source를 **GitHub Actions**로 변경. `main`의 `website/`가 바뀌면 배포.
