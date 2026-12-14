# zkvm/：検証器を RISC Zero の中で動かし、実行の証明を作る

kakehashi の検証器（`src/check.rs`）を、書き換えずに RISC Zero zkVM のゲストとして動かす。
三つの JSON（公開された表、ポリシー、ログ）は秘密の入力にする。外に出すのは次の主張（journal）だけ。

- 表の root
- ポリシーの指紋
- ログの SHA-256
- 判断の件数と、満たす／未参照／棄権のそれぞれの件数

ログの中身（どの節を読んだか、何を判断したか）は出さない。

## 動かす

```sh
# 入れる（初回だけ）
curl -L https://risczero.com/install | bash && rzup install

cargo build --release
./target/release/kakehashi-zk prove ../examples/published.json ../examples/policy.json ../examples/trace_good.json out/receipt_good.json
./target/release/kakehashi-zk verify out/receipt_good.json
```

## 測った結果（2026-12-14、Apple Silicon 8 コア・メモリ 8GB、CPU のみ、RISC Zero 3.1.0）

| ログ | 主張 | 実行サイクル | 証明の生成 | 証明の大きさ | 検証 |
|---|---|---|---|---|---|
| good（読んでから処方） | 満たす 1、未参照 0 | 795,053 | 209 秒 | 584 KB | 0.013 秒 |
| missing（読まずに処方） | 満たす 0、未参照 1 | 491,469 | 213 秒 | 584 KB | — |

- どちらも image ID は `66723de38a622083cd14ad39445c3f8a09fc5e1724b3a7ba09e66d3b6f37921a`（検証器のプログラムの指紋）。
- 改ざんの確認：missing の receipt の主張を「満たす 1、未参照 0」に書き換えると、検証で弾かれる（claim digest が合わない）。
- 生成に約 3.5 分、元の実行は 1 秒未満。設計で見積もった「千倍以上」の範囲に入る。

## この証明が示すこと／示さないこと

- **示す：** 「image ID がこの値の検証器に、ハッシュがこの値のログを入れて実行すると、この件数が出る」。検証する人は、ログもポリシーの本文も見ずに確かめられる。
- **示さない：**
  - ログが実際の処理と一致し、抜けがないこと。
  - ポリシーのルールそのものが正しいこと。
  - 資料の本文が正しいこと。
  - 読んだ内容を正しく使ったこと。

  これらは、検証器の出力の「人間が議論して決めること」と同じで、zkVM に入れても変わらない。
- **前提：**
  - RISC Zero の証明系と、そのセットアップが健全であること。
  - image ID が、公開したこのソースから再現できること。再現できる（reproducible な）ビルドは、まだ確かめていない。
  - SHA-256 の衝突耐性。

## 弱い所（正直に）

- **ログのハッシュはそのまま出している。** ログの候補が少なければ、総当たりで当てられる。秘密の乱数（salt）を混ぜてからハッシュするべき。未対応。
- **ゼロ知識性を確かめていない。** RISC Zero の receipt が入力について何も漏らさないかを、自分では確かめていない。succinct の receipt は STARK のままで、Groth16 への包み直し（オンチェーン向け）はしていない。
- **GPU（Metal）を使っていない。** すべて CPU で動かした。

## Groth16 への包み直し（試したが、この機械ではできなかった）

`kakehashi-zk prove-groth16` は、succinct の receipt を Groth16 に包み直す。成功すれば、約 260 バイトの seal になり、RISC Zero の検証コントラクトで Ethereum 上で確かめられる。

- 包み直しは、RISC Zero の Docker イメージ（`risczero/risc0-groth16-prover`、amd64 専用）で動く。Apple Silicon では、`DOCKER_DEFAULT_PLATFORM=linux/amd64` と、ホームの下の `RISC0_WORK_DIR` が要る。
- メモリ 8GB の機械で、Docker に 6GB を割いても、メモリ不足（終了コード 137）で止まった。
- そのため、Ethereum で確かめる道は、所属の主張だけを circom で書いた `../snark/` で示した。
