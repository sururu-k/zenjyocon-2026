summary: 判断の前に、本物の版を読んだかを確かめる（SWITCHA-Kakehashi を手元で動かす）
id: kakehashi-codelab
categories: cryptography, formal-verification
status: Published
authors: 村上 大岳

# Kakehashi を手元で動かす

## はじめに
Duration: 2

この手順では、SWITCHA-Kakehashi の検証器を手元で動かし、「判断の前に、求められた資料を、本物の版で読んだか」を三値（満たす・未参照・棄権）で確かめます。

学べること：

- 資料を節に区切り、Merkle 木の root で「公式の表」を作る
- ポリシー（何を先に読むか）とログ（参照と判断の並び）を検証器に通す
- 書き換え・古い版・読み忘れ・順序違いで、判定がどう変わるか
- 同じ検証器を、ゼロ知識証明（RISC Zero、Groth16）と Lean でどこまで確かめたか

薬も資料も架空です。本物の医療情報は使いません。

## まずブラウザで試す
Duration: 3

インストールなしで試すなら、`../sandbox/index.html` を開きます。

1. 何も変えずに開くと「満たす」になる
2. 「相互作用の節を読んだ」を外すと「未参照」
3. 読んだ時期を「処方のあと」にすると「未参照」
4. 「禁忌の本文を書き換えてから読む」を入れると「棄権」
5. 「古い版の表を読む」を入れると「棄権」

画面の上に、ブラウザで計算した root と公開 root が一致することが出ます。

## 準備
Duration: 5

- Rust（stable）
- 任意：RISC Zero（`rzup`）、Node.js と circom・snarkjs、Lean 4（elan）

```sh
git clone https://github.com/sururu-k/zenjyocon-2026.git
cd zenjyocon-2026/kakehashi
cargo test
```

macOS で `cc` のリンクが失敗するときは、`SDKROOT` に新しすぎない SDK を指定します。

## 公式の表とポリシーを見る
Duration: 5

```sh
cat examples/sections.json    # 架空の薬 3 種 × 3 節（禁忌・相互作用・用法）
cat examples/published.json   # 発行元が公開する root
cat examples/policy.json      # prescribe:薬 の前に、禁忌と相互作用を読む
```

ポリシーには `author`（作者）と `reason`（理由）が必須です。規則が正しいかは機械ではなく人が議論するので、誰が何のために書いたかを残します。

## 5 種類のログを検証する
Duration: 10

```sh
for t in good missing order forged stale; do
  echo "== $t"
  cargo run -q -- verify examples/published.json examples/policy.json examples/trace_$t.json --ledger examples/ledger.json
done
```

| ログ | 起きたこと | 期待する判定 |
|---|---|---|
| good | 禁忌と相互作用を読んでから処方 | 満たす |
| missing | 相互作用を見ずに処方 | 未参照 |
| order | 処方したあとに参照 | 未参照 |
| forged | 禁忌の本文を書き換えた | 棄権 |
| stale | 古い版の表を見た | 棄権 |

出力には、判定ごとに頼る前提と、台帳でそれを誰が受け入れたかが並びます。

## 普通のログに、あとから証明を付ける
Duration: 5

```sh
cargo run -- record examples/sections.json examples/plain_log.json out.json
cargo run -- policy-diff examples/policy.json examples/policy_weaker.json
```

`record` は、普段の普通のログ（節の ID と判断の並び）に所属の証明を付けます。`policy-diff` は、規則を弱めた所を出します。

## 検証器を zkVM の中で動かす（任意）
Duration: 15

```sh
cd zkvm && cargo build --release
./target/release/kakehashi-zk prove ../examples/published.json ../examples/policy.json ../examples/trace_good.json out/receipt_good.json
./target/release/kakehashi-zk verify out/receipt_good.json
```

外に出るのは、表の root、ポリシーの指紋、ログのコミットメント SHA256(salt ‖ ログ)、件数だけです。生成は CPU で約 3.5 分、検証は 0.013 秒でした（Apple Silicon 8 コア・メモリ 8GB）。

## どの節かを隠して所属を示す（任意）
Duration: 15

```sh
cd snark && npm install && ./run.sh aoba/interactions
```

葉と兄弟のビットを 0 か 1 に縛り、左右の向きを回路の中で決めています。セットアップは 1 人分で、デモの水準です。

## Lean の定理を検査する（任意）
Duration: 5

```sh
cd lean && lean Kakehashi.lean
```

検査するのは芯の定理（健全性 `satisfied_sound` と完全性 `satisfied_complete`）だけです。抽象化したモデルについての定理で、Rust の実装そのものの証明ではありません。

## まとめ
Duration: 2

- 確かめられたこと：選んだモデルの中で、「満たす」と出ることと、判断の前に本物の版を読んだことが一致する
- 確かめられないこと：規則が正しいか、読んだ内容を正しく使ったか、ログに抜けがないか
- 確かめられない所は、前提として台帳に置き、誰が引き受けたかを残す

外部の監査は受けていません。
