# leanvm/：leanVM で、節の所属を証明する

leanVM（[leanEthereum/leanMultisig](https://github.com/leanEthereum/leanMultisig)、コミット `ee8618e` に固定）は、Ethereum の耐量子署名をまとめるための最小の zkVM。
ここでは、kakehashi の小さく固定した主張の一つ「この節は、公開された表に含まれる」を、leanVM の上で証明する。

## しくみ

- 葉は kakehashi と同じ、節ごとの SHA-256 の葉ハッシュ。
- その上に、leanVM が組み込みで持つ Keccak で木を組む。内部ノードは `keccak256::hash_pair(左, 右)`、葉の数は 2 の冪まで 0 で埋める。
  - この Keccak 木の root は、kakehashi の SHA-256 木の root とは別の値になる。発行元は二つ目の root として公開する。
- leanVM のプログラム（zkDSL）は、hint で受け取った葉・兄弟・向きから root を計算し、公開入力の root と一致させる。向きは `d·d = d` で 0 か 1 に縛る。

## 動かす

```sh
cargo build --release
./target/release/kakehashi-leanvm ../examples/sections.json aoba/interactions
```

## 測った結果（2026-12-14、Apple Silicon 8 コア・メモリ 8GB、CPU のみ）

| 節の数 | 木の深さ | 証明の生成 | 検証 | 証明の大きさ | 最大メモリ |
|---|---|---|---|---|---|
| 9 | 4 | 0.10 秒 | 0.007 秒 | 188 KB | 約 21 MB |

- **改ざんの確認：** 本文を一文字変えた節では、実行の途中で書き込みの矛盾が出て、証明が作れない。
- **RISC Zero との比較：** 同じ機械で、検証器全体を RISC Zero で動かすと約 3.5 分かかる（`../zkvm/`）。leanVM は所属の確認だけなので速い。ただし、比べている計算が違う。

## 正直に書いておくこと

- **ゼロ知識かどうかは分からない。** leanVM の README と文書には、ゼロ知識性（hiding）の記述が見当たらなかった。署名をまとめるための zkVM なので、計算の正しさを短く示すこと（succinctness）が目的で、入力を隠すことは目的にしていないと考えられる。
  - そのため、「どの節かが証明から漏れない」とは言えない。
  - 言えるのは「公開された root の木に含まれる葉について、所属の計算が正しく行われた」ことまで。
  - 隠したい場合は、ゼロ知識の証明系（Groth16 など）で包む必要がある。
- **leanVM 自体がまだ安定版ではない。** README に "not production ready" とある。
- **判断より前に読んだか（順序）は、ここでは扱っていない。** 順序を含む主張は `../zkvm/`（RISC Zero）が担う。
