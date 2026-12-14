#!/usr/bin/env bash
# Groth16：セットアップ → 証明 → 検証 → Solidity の検証コントラクト。
# Powers of Tau：公開セレモニーのファイル（Hermez の 2^18）は、2026-12 時点で取得先がすべて 403。
# そのため、この機械で 1 人分の貢献をして作る（デモ用。本番には多人数のセレモニーが要る）。
set -euo pipefail
cd "$(dirname "$0")"
export NODE_OPTIONS=--max-old-space-size=6144
PTAU=ptau/local_18_final.ptau
mkdir -p ptau build
t() { local s=$(date +%s); "$@"; echo "  （$(( $(date +%s) - s )) 秒）"; }
if [ ! -f "$PTAU" ]; then
  echo "powers of tau（2^18、この機械で 1 人分）"
  npx snarkjs powersoftau new bn128 18 ptau/pot_0.ptau >/dev/null
  npx snarkjs powersoftau contribute ptau/pot_0.ptau ptau/pot_1.ptau --name="kakehashi-local" -e="$(head -c 32 /dev/urandom | xxd -p -c 64)" >/dev/null
  npx snarkjs powersoftau prepare phase2 ptau/pot_1.ptau "$PTAU" >/dev/null
  rm -f ptau/pot_0.ptau ptau/pot_1.ptau
fi
SECTION="${1:-aoba/interactions}"
node gen.js ../examples/sections.json "$SECTION"
circom membership.circom --r1cs --wasm -o build >/dev/null
echo "witness";  t node build/membership_js/generate_witness.js build/membership_js/membership.wasm input.json build/witness.wtns
if [ ! -f build/membership_final.zkey ]; then
  echo "setup（回路ごと）"; t npx snarkjs groth16 setup build/membership.r1cs "$PTAU" build/membership_0.zkey >/dev/null
  echo "contribute"; t npx snarkjs zkey contribute build/membership_0.zkey build/membership_final.zkey --name="kakehashi" -e="$(head -c 32 /dev/urandom | xxd -p -c 64)" >/dev/null
  npx snarkjs zkey export verificationkey build/membership_final.zkey verification_key.json
  npx snarkjs zkey export solidityverifier build/membership_final.zkey KakehashiMembershipVerifier.sol
fi
echo "prove"; t npx snarkjs groth16 prove build/membership_final.zkey build/witness.wtns proof.json public.json
echo "verify"; t npx snarkjs groth16 verify verification_key.json public.json proof.json
node -e '
const p=require("./public.json"), e=require("./expected.json");
console.log("公開値（root の上下 128 ビット）", p);
console.log(p[0]===e.rootHi && p[1]===e.rootLo ? "公開された kakehashi の root と一致" : "root と一致しない");'
wc -c proof.json | awk '{print "proof.json " $1 " バイト"}'
