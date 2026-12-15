# kaisetsu：SWITCHA-Kakehashi の解説（約 100 分）

公開先：<https://sururu-k.github.io/zenjyocon-2026/kaisetsu/>

書類審査と一緒に読んでもらう解説。発表用の短いスライド（リポジトリ直下の `index.html`）とは別に、考えた道筋と作ったものを全部並べた。

形式は [tanahiro2010/slides](https://github.com/tanahiro2010/slides) にならい、1 つの発表の原稿・記事・素材・デモを 1 つのフォルダに置く。スライドの記法は [ippon-slides](https://github.com/tanahiro2010/ippon-slides)（1 枚 1 メッセージ、MIT）に合わせた。

| ファイル | 中身 |
|---|---|
| `slide.md` | スライドの原稿（ippon-slides の記法）。`::note::` 以降は読み上げ用のメモ |
| `index.html` | `slide.md` から作った HTML（`python3 build.py`） |
| `article.md` | 同じ内容の記事版 |
| `references.md` | 参考文献（元の論文・規格・記録） |
| `draft.md` | 素材：引用した会話とメモの出どころ |
| `codelab/claat.md` | 手元で動かす手順（claat の形式） |
| `sandbox/` | デモ。`index.html` をブラウザで開くと検証器が動く |
| `img/` | 画像 |
| `theme.css` | 本家の ippon-slides で作り直すときの見た目 |
| `build.py` | `slide.md` を HTML にする小さな変換器 |

## 作り方

```sh
python3 build.py                                      # index.html を作る（依存なし）
# 本家の ippon-slides で作るなら
npx ippon-slides build slide.md --html --css theme.css
```

`build.py` は ippon-slides の記法のうち、この解説で使う分だけを読む。独自に足したのは `::demo src=...::`（デモを埋め込む）だけで、本家ではこの行は文字のまま出る。

## 操作

→ / スペース / クリックで次へ、← で前へ、P（または N）で読み上げ用のメモ、Home / End で最初と最後。
