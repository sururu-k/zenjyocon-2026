# 全国情報教育コンテスト 2026：SWITCHA-Kakehashi

愛知県大会で発表した Sumi（見せずに、確かめる。） の続き。外に出す成果物だけを置くリポジトリ。

- **解説（約 100 分、書類と一緒に読む用）**：<https://sururu-k.github.io/zenjyocon-2026/kaisetsu/>（`kaisetsu/`。原稿・記事・参考文献・デモ）
- **作品説明補足資料（PDF）**：[SWITCHA-Kakehashi_作品説明補足資料.pdf](SWITCHA-Kakehashi_作品説明補足資料.pdf)（解説をスライドと読み上げメモにした版）
- **スライド**：<https://sururu-k.github.io/zenjyocon-2026/>（`index.html` が `slides.md` を読む。31 枚。→／スペースで次へ、S で読み上げメモ）。中心はエージェント保険：機械が確かめた範囲と、人が引き受ける範囲を分けて保険に渡す。PowerPoint 版（各ページを画像で、読み上げメモつき）は `slides/SWITCHA-Kakehashi_成果物.pptx`
- **思想**：[思想.md](思想.md)。誰が言うかより、何が確かめられたか
- **思想のスライド「分からなくなったことを、証明する」**：<https://sururu-k.github.io/zenjyocon-2026/shisou/>（Slidev、22 枚）。形式化への批判を受け止め、三値（満たす・未参照・棄権）で答える。PDF・PPTX（各ページを画像で）は `slides/`。原稿とスライドの型は [shisou-src/](shisou-src/)
- **コード**：[kakehashi/](kakehashi/)。判断の前に、求められた資料を見たかを、中身を見せずに確かめる検証器（Rust）。Lean の仕様、zkVM、Groth16（Ethereum の検証コントラクト）、leanVM の試作つき

## 確かめたこと・確かめていないこと

- Rust の単体テスト 24 件と仕様との突き合わせ、Lean 4.36.0 の検査、zkVM・Groth16・leanVM の証明の生成と検証は、手元で動かした。結果は各ディレクトリの README にある。
- 外部の監査は受けていない。Groth16 のセットアップは 1 人分でデモ用。leanVM はゼロ知識ではない（開発元が明記し、証明からどの節かが特定できた）。
- 薬・資料・病院・ログはすべて架空。実在の個人情報は扱っていない。
