# snark/：節の所属を Groth16 で示し、Ethereum 上で確かめる

kakehashi の小さく固定した主張の一つ「この節は、公開された表に含まれる」を、**どの節かを明かさずに** Groth16 で示す。
回路は circom で書き、Ethereum の検証コントラクト（Solidity）も書き出す。ACP Week 6 スライド14の「Solidity verifier templates（Groth16 / PLONK / STARK）」の道。

## しくみ

- 木は kakehashi の SHA-256 の Merkle 木そのもの（`src/merkle.rs` と同じ形）。
  - 葉 = SHA256(0x00 ‖ ID の長さ ‖ ID ‖ 本文)
  - 内部ノード = SHA256(0x01 ‖ 左 ‖ 右)
  - 奇数個の段では、末尾をそのまま持ち上げる。
- 回路（`gen.js` が節の数に合わせて生成）への入力：
  - 秘密：葉（256 ビット）、兄弟、どの節か（idx）。
  - 公開：root の上下 128 ビット。
- 各段の左右と、持ち上げるかどうかは、idx から回路の中で決める。証明する人が自由に選べないので、内部ノードを葉と偽ることはできない。

## 動かす

```sh
npm install                  # snarkjs、circomlib
./run.sh aoba/interactions   # 初回は powers of tau と回路ごとのセットアップを作る
cd eth && forge install foundry-rs/forge-std --no-git && forge test --gas-report
```

## 測った結果（2026-12-14、Apple Silicon 8 コア・メモリ 8GB）

| 項目 | 値 |
|---|---|
| 制約の数 | 非線形 241,365、線形 13,640（2^18 に収まる） |
| 証明の生成 | 8 秒 |
| 検証（snarkjs） | 1 秒未満 |
| 証明（proof.json） | 805 バイト（Groth16 は群の要素 3 つ） |
| Ethereum での検証 | 195,773 gas（`verifyProof`、Foundry の手元のチェーン） |
| 初回だけの準備 | powers of tau と回路ごとのセットアップで約 1 時間 |

## 確かめたこと

- **root との一致：** 公開値は、kakehashi が公開している root（`examples/published.json` の `027c58…`）と一致する。
- **どの節か区別できない：** `aoba/interactions` と `kiri/contraindications` の証明は、公開値が完全に同じ。証明の本体は乱数が入るので、毎回別物になる。
- **書き換えは弾かれる：** root を 1 ビット変えると、snarkjs でも Solidity でも検証に落ちる。
- `eth/test/Membership.t.sol` の 4 本のテストがすべて通る。

## 正直に書いておくこと

- **セットアップの信頼：** 公開セレモニーの powers of tau（Hermez の 2^18）は、2026-12 時点で取得先がすべて 403 だった。
  - そのため、この機械で 1 人分の貢献をして作った。回路ごとの段階（phase 2）も 1 人分。
  - つまり、セットアップに使った秘密の値（toxic waste）を知りえたのはこの機械だけで、これを知る者は偽の証明を作れる。デモ用で、本番には多人数のセレモニーが要る。
  - `ptau/` と `build/` は大きいので、リポジトリに入れていない。`verification_key.json` と `KakehashiMembershipVerifier.sol` は、このセットアップに対応する。
- **主張は所属だけ：** 「判断より前に読んだ」という順序や、ポリシーとの照合は、この回路には入っていない。それらは `../zkvm/`（RISC Zero）が担う。
- **節の数ごとに回路が要る：** 表の大きさ（段の大きさ）が変わると、回路とセットアップを作り直す。設計で書いた「主張の形が変わると、回路の作り直しが要る」の具体例。
- **RISC Zero の証明の Groth16 への包み直しは、この機械ではできなかった：** 包み直しは amd64 の Docker イメージで動く。メモリ 8GB の機械で、6GB を割いても、メモリ不足（終了コード 137）で止まった。
