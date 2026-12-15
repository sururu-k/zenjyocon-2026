# スライドの型（Slidev）

村上の過去のスライドのよいところを合わせた型。

| 元 | 取り入れたこと |
|---|---|
| 全情コン（SWITCHA-Kakehashi） | 見出しは問い。結論は下に 1 行（`.takeaway`）。出典を小さく（`.source`） |
| CSS2026 | 左寄せ、上に小さな区分（`.eyebrow`）、紺の大見出し、ページ番号、話し原稿（`<!-- -->`） |
| ACP Week 6 | 表紙は大きな太字。出典を毎ページ下に |
| tanahiro2010/slides | 飾らない白地。原稿 1 つから、スライドと書き出しを全部作る |

枠なし、水色の塗りなし、オレンジなし。三値の色（`.ok` 満たす、`.unref` 未参照、`.abstain` 棄権、`.ng` 不合格）。

```sh
npm install
npm run dev                         # 手元で見る
BASE=/リポジトリ名/shisou/ npm run build   # GitHub Pages 用
npm run export                      # PDF、ページごとの PNG、PPTX（各ページを画像で貼ったもの）
```
