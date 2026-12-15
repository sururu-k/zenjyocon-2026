#!/usr/bin/env node
/*
 * この解説を PDF（作品説明補足資料）にする。
 *   node export-pdf.cjs            → SWITCHA-Kakehashi_作品説明補足資料.pdf
 *   node export-pdf.cjs --notes=below   読み上げメモをスライドの下に重ねる（既定は次のページ）
 * このフォルダを手元の小さな http サーバーで配り、Reveal.js の印刷モード（?print-pdf）を
 * Chromium で開いて page.pdf で書き出す。Reveal.js は CDN から読むので、ネットにつながっている必要がある。
 * Playwright は新しく入れない。PLAYWRIGHT_MODULE か、下の候補の順に探す。
 */
const http = require('http');
const fs = require('fs');
const path = require('path');

const HERE = __dirname;
const OUT = path.join(HERE, 'SWITCHA-Kakehashi_作品説明補足資料.pdf');
const below = process.argv.includes('--notes=below');

function loadPlaywright() {
  for (const c of [process.env.PLAYWRIGHT_MODULE, 'playwright-chromium', 'playwright',
    '/Users/hiro/shisou-slidev/node_modules/playwright-chromium'].filter(Boolean)) {
    try { return require(c); } catch (_) { /* 次へ */ }
  }
  console.error('Playwright が見つからない。PLAYWRIGHT_MODULE に node_modules/playwright-chromium の場所を入れる。');
  process.exit(2);
}

const TYPES = { '.html': 'text/html; charset=utf-8', '.md': 'text/markdown; charset=utf-8', '.png': 'image/png',
  '.jpg': 'image/jpeg', '.svg': 'image/svg+xml', '.css': 'text/css', '.js': 'text/javascript' };
const server = http.createServer((req, res) => {
  const u = decodeURIComponent(new URL(req.url, 'http://x').pathname);
  const f = path.join(HERE, u.endsWith('/') ? u + 'index.html' : u);
  if (!f.startsWith(HERE) || !fs.existsSync(f) || fs.statSync(f).isDirectory()) { res.writeHead(404); return res.end(); }
  res.writeHead(200, { 'Content-Type': TYPES[path.extname(f)] || 'application/octet-stream' });
  fs.createReadStream(f).pipe(res);
});

server.listen(0, '127.0.0.1', async () => {
  const port = server.address().port;
  const { chromium } = loadPlaywright();
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage();
    const url = `http://127.0.0.1:${port}/index.html?print-pdf${below ? '&notes=below' : ''}`;
    await page.goto(url, { waitUntil: 'networkidle', timeout: 60000 });
    await page.waitForFunction(() => window.Reveal && Reveal.isReady() && document.querySelectorAll('.pdf-page').length > 0, null, { timeout: 60000 });
    await page.waitForFunction(() => [...document.images].every(i => i.complete), null, { timeout: 30000 });
    await page.waitForTimeout(500);
    const pages = await page.evaluate(() => document.querySelectorAll('.pdf-page').length);
    await page.pdf({ path: OUT, printBackground: true, preferCSSPageSize: true });
    const mb = (fs.statSync(OUT).size / 1024 / 1024).toFixed(1);
    console.log(`書き出した：${OUT}（Reveal のページ ${pages}、${mb} MB）`);
  } finally {
    await browser.close();
    server.close();
  }
});
