# SWITCHA-Kakehashi — 見るべき資料を、見たのか

AI エージェントや人が判断するとき、「判断の前に、求められた資料（添付文書の禁忌など）を見たか」を、資料の中身やログの全体を見せずに確かめる。結果は判定ではなく、三つに分けて出す。

1. **機械が閉じたこと**：求められた節を、判断より前に、公式の表への所属を証明して参照した（または、していない）。
2. **棄権**：本文が表にない、古い版を見た、規則がない、など。機械は決めない。
3. **人間が議論して決めること**：ポリシーそのもの、読んだ内容の使い方、表の中身、ログの完全性、ハッシュの前提。誰が受け入れたかを台帳に残す。

設計：[docs/設計.md](docs/設計.md)

## 動かす

```sh
cargo test                                   # 24 件＋仕様との突き合わせ（ランダム 20000 本）
cargo run -- demo examples                   # 架空の薬の例一式を作る
cargo run -- verify examples/published.json examples/policy.json examples/trace_good.json --ledger examples/ledger.json
cargo run -- verify examples/published.json examples/policy.json examples/trace_forged.json --ledger examples/ledger.json
```

```sh
cargo run -- record examples/sections.json examples/plain_log.json out.json   # 普通のログに所属の証明を付ける
cargo run -- policy-diff examples/policy.json examples/policy_weaker.json     # ポリシーの差分
```

ログ 5 種：`good`（満たす）、`missing`（相互作用を見ずに処方）、`forged`（禁忌の本文を書き換えた）、`stale`（古い版の表）、`order`（処方したあとに参照）。薬も資料も架空。

macOS で `cc` のリンクが失敗するときは、`SDKROOT` に新しすぎない SDK（例：`/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk`）を指定する。

## Codex につなぐデモ

本物の Codex を、台本どおりに動く手元の偽のモデルにつなぎ、提供元との境目で「読んだ」と「決めた」を観測して確かめる。外部の API にはつながない。

```sh
./demo/codex/run.sh
```

セキュリティ方針の節を読んでから認証のコードを変えると「満たす」、読まずに変えると「未参照」になる。
観測するアダプターは `adapters/provider_boundary/`、ほかのアダプターの設計は `docs/アダプター設計.md`。
証明の試作（`zkvm/`、`snark/`、`leanvm/`）を、性能・セキュリティ・プライバシー・法律の四つで点検した結果は `docs/実装の点検.md`。

## 状態

Rust の核は動く。Lean の仕様と定理（芯を抽象化したモデルの健全性・完全性）は、Lean 4.36.0 で検査済み（`lean/`）。検証器を RISC Zero zkVM の中で動かし、実行の証明（receipt）を作って確かめた（`zkvm/`。CPU で約 3.5 分、検証 0.013 秒）。節の所属を Groth16 で、どの節かを明かさずに示し、Ethereum の検証コントラクトで確かめた（`snark/`。証明 8 秒、検証 195,773 gas。セットアップは 1 人分でデモ用）。同じ所属の確認を leanVM でも動かした（`leanvm/`。0.1 秒。ゼロ知識性は未確認）。外部の監査も受けていない。
