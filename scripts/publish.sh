#!/usr/bin/env bash
# 의존 순서대로 crates.io에 배포. 재실행 시 올라간 것은 건너뜀
set -euo pipefail
cd "$(dirname "$0")/.."

crates=(streaming-core-rs chzzk-rs cime-rs soop-rs toonation-rs weflab-rs youtube-live-rs twitch-live-rs streaming-rs)
version=$(sed -n '/^\[workspace.package\]/,/^\[workspace.dependencies\]/s/^version = "\(.*\)"/\1/p' Cargo.toml)
[ -n "$version" ] || { echo "버전을 찾을 수 없음" >&2; exit 1; }
wait_seconds=${RATE_LIMIT_WAIT:-610}
log=$(mktemp)
trap 'rm -f "$log"' EXIT

published() {
  curl -fsS "https://index.crates.io/${1:0:2}/${1:2:2}/$1" 2>/dev/null | grep -q "\"vers\":\"$version\""
}

for crate in "${crates[@]}"; do
  if published "$crate"; then
    echo "== $crate $version: 이미 배포됨"
    continue
  fi
  for attempt in $(seq 1 12); do
    echo "== $crate $version 배포 (시도 $attempt)"
    if cargo publish -p "$crate" 2>&1 | tee "$log"; then
      break
    fi
    if grep -qiE '429|too many' "$log" && [ "$attempt" -lt 12 ]; then
      echo "crates.io 속도 제한. ${wait_seconds}초 뒤 재시도"
      sleep "$wait_seconds"
    else
      exit 1
    fi
  done
done
echo "전체 배포 완료: $version"
