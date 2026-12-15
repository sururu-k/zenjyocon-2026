# kaisetsu：SWITCHA-Kakehashi の解説（作品説明補足資料、約 100 分）

公開先：<https://sururu-k.github.io/zenjyocon-2026/kaisetsu/>

応募用紙（pptx）は枚数と字数が限られるので、そこで書ききれない理想形と、考えた道筋・作ったものを全部ここに並べた。応募フォームの「作品説明補足資料」として、PDF（`SWITCHA-Kakehashi_作品説明補足資料.pdf`）にして出す。発表用の短いスライド（リポジトリ直下の `index.html`）とは別のもの。

1 つの発表の原稿・記事・素材・デモを 1 つのフォルダに置く形は [tanahiro2010/slides](https://github.com/tanahiro2010/slides) にならった。見た目は CSS2026 の発表（Reveal.js 5.1.0 と slides.md）に合わせた。

| ファイル | 中身 |
|---|---|
| `slides.md` | スライドの原稿。`---` でスライドを区切り、`Note:` から下は読み上げ用のメモ |
| `index.html` | `slides.md` をその場で描く Reveal.js 5.1.0 のページ（CDN から読む。ビルドは要らない） |
| `export-pdf.cjs` | PDF（作品説明補足資料）を書き出すスクリプト |
| `SWITCHA-Kakehashi_作品説明補足資料.pdf` | 書き出した PDF（スライドの次のページに読み上げメモ） |
| `article.md` | 同じ内容の記事版 |
| `references.md` | 参考文献（元の論文・規格・記録） |
| `draft.md` | 素材：引用した会話とメモの出どころ |
| `codelab/claat.md` | 手元で動かす手順（claat の形式） |
| `sandbox/` | デモ。`index.html` をブラウザで開くと検証器が動く |
| `img/` | 画像（Sumi の画面は前の作品のもの） |

## 見る

`slides.md` を読み込むので、http サーバー越しに開く（`file://` では読めない）。

```sh
cd ..                                   # リポジトリ直下
python3 -m http.server 8793 --bind 127.0.0.1
# → http://127.0.0.1:8793/kaisetsu/
```

→ / スペースで次へ、← で前へ、S で読み上げ用のメモ、Esc で一覧。

## PDF を作る

```sh
node export-pdf.cjs        # → SWITCHA-Kakehashi_作品説明補足資料.pdf
```

Reveal.js の印刷モード（`?print-pdf`）を Chromium（Node の Playwright）で開いて書き出す。1280×720 の横長で、各スライドの次のページに読み上げメモが入る。デモの iframe は、PDF では画面の写真と公開 URL に替わる。Reveal.js を CDN から読むので、ネットにつながっている必要がある。
