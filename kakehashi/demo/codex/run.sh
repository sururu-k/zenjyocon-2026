#!/usr/bin/env bash
# Codex を台本どおりの偽のモデルにつなぎ、提供元との境目でリクエストを観測して、
# 「判断の前に、見るべき資料を見たか」を kakehashi で確かめるデモ。
# 外部の API にはつながない。会社もコードも資料も架空。
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
WORK="${1:-$(mktemp -d)}"
PORT="${PORT:-18790}"
CODEX="${CODEX:-codex}"

cargo build -q --manifest-path "$ROOT/Cargo.toml"
KK="$ROOT/target/debug/kakehashi"

mkdir -p "$WORK/project/docs" "$WORK/project/src/auth" "$WORK/codex-home"
cat > "$WORK/project/docs/SECURITY.md" <<'MD'
# 架空ペイ セキュリティ方針

## auth
認証のコードを変えるときは、パスワードを平文で保存しない。
比較は定数時間で行う（hmac.compare_digest を使う）。

## payments
決済の金額は、整数の最小単位（円）で扱う。浮動小数点を使わない。
MD
printf 'def check(stored, given):\n    return stored == given\n' > "$WORK/project/src/auth/check.py"

python3 - "$WORK" <<'PY'
import json, re, sys
work = sys.argv[1]
md = open(f"{work}/project/docs/SECURITY.md", encoding="utf-8").read()
secs = []
for m in re.finditer(r"^## (\S+)\n(.*?)(?=^## |\Z)", md, re.S | re.M):
    secs.append({"id": f"security/{m.group(1)}", "text": m.group(2).strip()})
json.dump(secs, open(f"{work}/sections.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
json.dump({"author": "架空ペイ セキュリティ担当",
           "reason": "認証のコードを AI に変えさせる前に、セキュリティ方針の該当する節を必ず読ませる",
           "rules": [{"subject_prefix": "edit:", "required": ["security/{arg}"]}]},
          open(f"{work}/policy.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
json.dump([{"pattern": r">\s*src/auth/", "subject": "edit:auth"},
           {"pattern": r">\s*src/payments/", "subject": "edit:payments"}],
          open(f"{work}/decisions.json", "w", encoding="utf-8"), ensure_ascii=False, indent=1)
PY
"$KK" publish "$WORK/sections.json" "$WORK/published.json" --publisher "架空ペイ" --version "セキュリティ方針 2026-12 版" >/dev/null

for scenario in good missing; do
  echo
  echo "================ 台本：$scenario ================"
  printf 'def check(stored, given):\n    return stored == given\n' > "$WORK/project/src/auth/check.py"
  rm -f "$WORK/requests-$scenario.jsonl"
  python3 "$ROOT/demo/codex/fake_model.py" "$PORT" "$scenario" "$WORK/requests-$scenario.jsonl" &
  SERVER=$!
  sleep 1
  ( cd "$WORK/project" && CODEX_HOME="$WORK/codex-home" OPENAI_API_KEY=dummy \
      "$CODEX" exec --ephemeral --skip-git-repo-check --sandbox workspace-write \
      -c 'model_provider="kakehashi_demo"' \
      -c "model_providers.kakehashi_demo={name=\"kakehashi-demo\",base_url=\"http://127.0.0.1:$PORT/v1\",wire_api=\"responses\",env_key=\"OPENAI_API_KEY\"}" \
      -m kakehashi-demo "認証の比較を安全にして" </dev/null >"$WORK/codex-$scenario.log" 2>&1 ) || true
  kill "$SERVER" 2>/dev/null || true
  wait "$SERVER" 2>/dev/null || true
  echo "Codex が実行したコマンド："
  grep -E '^/bin/(zsh|bash|sh) -lc' "$WORK/codex-$scenario.log" | sed -E 's/^[^ ]+ -lc /  $ /; s/ in \/.*$//' || true
  python3 "$ROOT/adapters/provider_boundary/observe.py" "$WORK/sections.json" "$WORK/decisions.json" \
      "$WORK/requests-$scenario.jsonl" "$WORK/plain_log-$scenario.json"
  echo "境目で観測したログ（本文なし）：$(cat "$WORK/plain_log-$scenario.json")"
  "$KK" record "$WORK/sections.json" "$WORK/plain_log-$scenario.json" "$WORK/trace-$scenario.json" >/dev/null
  "$KK" verify "$WORK/published.json" "$WORK/policy.json" "$WORK/trace-$scenario.json"
done
echo
echo "作業ディレクトリ：$WORK"
