# sandbox：手元で動かすデモ

## ブラウザのデモ（index.html）

`index.html` を開くだけで動く。Kakehashi の検証器の規則を JavaScript で書き直した簡易版で、
Merkle 木の作り方（葉に 0x00、内部に 0x01、節の ID の長さを前に付ける）は Rust 版（`../../kakehashi/src/merkle.rs`）と同じ。
ブラウザで計算した root は、`../../kakehashi/examples/published.json` の root と一致する。

- 禁忌・相互作用の節を読んだか、読んだ時期（処方の前・あと）、本文の書き換え、古い版を切り替えると、判定（満たす・未参照・棄権）が変わる。
- 判定ごとに、頼る前提を並べる。
- 薬も資料も架空。外部への通信はしない。

簡易版なので、判定の細かい順序（複数の不備が重なったとき）は Rust 版と違うことがある。正しい判定は Rust 版で確かめる。

## Rust 版で同じ 5 通りを確かめる

```sh
cd ../../kakehashi
cargo test
for t in good missing order forged stale; do
  cargo run -q -- verify examples/published.json examples/policy.json examples/trace_$t.json --ledger examples/ledger.json
done
```
