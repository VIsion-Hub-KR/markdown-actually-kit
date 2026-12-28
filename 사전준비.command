#!/bin/bash
# 마크다움 키트 사전 준비 (Mac): Xcode 명령줄 도구, Node.js, Rust를 확인하고 없으면 설치한다.
cd "$(dirname "$0")" || exit 1
ok=1
echo "== 마크다움 키트 사전 준비 (Mac)"

if ! xcode-select -p >/dev/null 2>&1; then
  echo "- Xcode 명령줄 도구가 없습니다. 설치 창이 뜨면 '설치'를 누르세요. 끝나면 이 파일을 다시 여세요."
  xcode-select --install
  exit 1
fi
echo "- Xcode 명령줄 도구: 있음"

node_major=$(node -v 2>/dev/null | sed -E 's/^v([0-9]+).*/\1/')
if [ -z "$node_major" ] || [ "$node_major" -lt 22 ]; then
  echo "- Node.js 22 이상이 없습니다. 공식 설치 파일을 받습니다(관리자 암호를 물을 수 있습니다)."
  ver=$(curl -fsSL https://nodejs.org/dist/index.json | python3 -c "import json,sys; print(next(r['version'] for r in json.load(sys.stdin) if r['lts'] and int(r['version'][1:].split('.')[0])>=22))")
  curl -fL -o /tmp/node-lts.pkg "https://nodejs.org/dist/${ver}/node-${ver}.pkg" && sudo installer -pkg /tmp/node-lts.pkg -target / || ok=0
fi
echo "- Node.js: $(node -v 2>/dev/null || echo 없음)"

[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
if ! command -v cargo >/dev/null 2>&1; then
  echo "- Rust가 없습니다. 공식 설치 도구(rustup)로 설치합니다."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y || ok=0
  . "$HOME/.cargo/env"
fi
rustup update stable >/dev/null 2>&1
echo "- Rust: $(rustc --version 2>/dev/null || echo 없음)"

if [ $ok = 1 ] && command -v npm >/dev/null && command -v cargo >/dev/null; then
  echo "사전 준비가 끝났습니다. Codex 앱을 껐다가 다시 켜세요."
  echo "CHECK_OK P0"
else
  echo "설치하지 못한 도구가 있습니다. 위 메시지를 확인하세요."
  echo "CHECK_FAIL P0"
fi
read -r -p "Enter를 누르면 창을 닫습니다."
