#!/usr/bin/env python3
"""slide.md（ippon-slides の記法）を、HTML 1 ファイル（index.html）にする小さな変換器。

ippon-slides（https://github.com/tanahiro2010/ippon-slides、MIT）の記法のうち、
この解説で使う分だけを読む：::title:: ::center:: ::wide:: size= bg= ::right:: ::note:: -# 、
見出し・段落・箇条書き・表・引用・コード（!! で強調）・画像。
独自に足したのは ::demo src=...:: だけ（ブラウザで動くデモを iframe で埋め込む）。
本家の ippon で作り直すときは `npx ippon-slides build slide.md --html --css theme.css`。
使い方：python3 build.py  → 同じフォルダに index.html を書く。
"""
import html, json, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
SRC = os.path.join(HERE, 'slide.md')
OUT = os.path.join(HERE, 'index.html')

def inline(t):
    t = html.escape(t, quote=False)
    t = re.sub(r'`([^`]+)`', r'<code>\1</code>', t)
    t = re.sub(r'\*\*(.+?)\*\*', r'<b>\1</b>', t)
    t = re.sub(r'(?<![\w*])\*([^*]+)\*(?!\w)', r'<em>\1</em>', t)
    t = re.sub(r'\[([^\]]+)\]\(([^)]+)\)', r'<a href="\2">\1</a>', t)
    return t

def image(line):
    m = re.match(r'!\[([^\]]*)\]\((\S+?)(?:\s+"((?:[^"\\]|\\.)*)")?\)\s*$', line.strip())
    if not m:
        return None
    alt, src, cap = m.group(1), m.group(2), (m.group(3) or '').replace('\\"', '"')
    fig = f'<figure><img src="{html.escape(src)}" alt="{html.escape(alt)}">'
    if cap:
        fig += f'<figcaption>{inline(cap)}</figcaption>'
    return fig + '</figure>'

def block(md):
    lines = md.split('\n')
    out, i = [], 0
    while i < len(lines):
        ln = lines[i]
        s = ln.strip()
        if not s:
            i += 1; continue
        if s.startswith('```'):
            lang = s[3:].strip()
            buf = []; i += 1
            while i < len(lines) and not lines[i].strip().startswith('```'):
                buf.append(lines[i]); i += 1
            i += 1
            rows = []
            for b in buf:
                hl = b.startswith('!! ')
                b2 = b[3:] if hl else b
                cls = ' class="hl"' if hl else ''
                if lang == 'console' and b2.startswith('$ '):
                    cls = ' class="cmd hl"' if hl else ' class="cmd"'
                rows.append(f'<span{cls}>{html.escape(b2) or " "}</span>')
            out.append(f'<pre data-lang="{lang}"><code>' + ''.join(rows) + '</code></pre>')
            continue
        m = re.match(r'::demo\s+(?:src=)?(\S+?)::$', s)
        if m:
            out.append(f'<iframe class="demo" src="{html.escape(m.group(1))}" title="デモ" loading="lazy"></iframe>')
            i += 1; continue
        m = re.match(r'(#{1,3})\s+(.*)', s)
        if m:
            n = len(m.group(1))
            out.append(f'<h{n}>{inline(m.group(2))}</h{n}>'); i += 1; continue
        if s.startswith('|'):
            rows = []
            while i < len(lines) and lines[i].strip().startswith('|'):
                rows.append(lines[i].strip()); i += 1
            cells = [[c.strip() for c in re.split(r'(?<!\\)\|', r)[1:-1]] for r in rows]
            body = [r for r in cells if not all(re.fullmatch(r':?-{3,}:?', c) for c in r)]
            h = '<table>'
            for k, r in enumerate(body):
                tag = 'th' if k == 0 else 'td'
                h += '<tr>' + ''.join(f'<{tag}>{inline(c)}</{tag}>' for c in r) + '</tr>'
            out.append(h + '</table>'); continue
        if s.startswith('>'):
            buf = []
            while i < len(lines) and lines[i].strip().startswith('>'):
                buf.append(lines[i].strip()[1:].strip()); i += 1
            out.append('<blockquote>' + inline(' '.join(buf)) + '</blockquote>'); continue
        if re.match(r'(-|\d+\.)\s', s):
            ordered = bool(re.match(r'\d+\.', s))
            items = []
            while i < len(lines) and (re.match(r'\s*(-|\d+\.)\s', lines[i]) or (lines[i].startswith('  ') and lines[i].strip())):
                l2 = lines[i]
                depth = (len(l2) - len(l2.lstrip())) // 2
                items.append((depth, re.sub(r'^\s*(-|\d+\.)\s+', '', l2)))
                i += 1
            def render(items, start=0, depth=0, ordered=False):
                tag = 'ol' if ordered else 'ul'
                h, k = f'<{tag}>', start
                while k < len(items) and items[k][0] >= depth:
                    d, t = items[k]
                    if d == depth:
                        h += f'<li>{inline(t)}'
                        k += 1
                        if k < len(items) and items[k][0] > depth:
                            sub, k = render(items, k, depth + 1)
                            h += sub
                        h += '</li>'
                    else:
                        k += 1
                return h + f'</{tag}>', k
            h0 = render(items, ordered=ordered)[0]
            mnum = re.match(r'\s*(\d+)\.', s)
            if ordered and mnum and mnum.group(1) != '1':
                h0 = h0.replace('<ol>', f'<ol start="{mnum.group(1)}">', 1)
            out.append(h0); continue
        img = image(s)
        if img:
            out.append(img); i += 1; continue
        buf = []
        while i < len(lines) and lines[i].strip() and not re.match(r'(```|#{1,3}\s|\||>|-\s|\d+\.\s|!\[|::)', lines[i].strip()):
            buf.append(lines[i].strip()); i += 1
        if not buf:
            buf.append(s); i += 1
        txt = ' '.join(buf)
        if txt.startswith('-# '):
            out.append(f'<p class="anno">{inline(txt[3:])}</p>')
        else:
            out.append(f'<p>{inline(txt)}</p>')
    return '\n'.join(out)

def parse(src):
    text = open(src, encoding='utf-8').read()
    fm = {}
    if text.startswith('---\n'):
        end = text.index('\n---\n', 4)
        for ln in text[4:end].split('\n'):
            if ':' in ln:
                k, v = ln.split(':', 1); fm[k.strip()] = v.strip()
        text = text[end + 5:]
    slides, cur, fence = [], [], False
    for ln in text.split('\n'):
        if ln.strip().startswith('```'):
            fence = not fence
        if ln.strip() == '---' and not fence:
            slides.append('\n'.join(cur)); cur = []
        else:
            cur.append(ln)
    slides.append('\n'.join(cur))
    return fm, [s.strip('\n') for s in slides if s.strip()]

NAMED = {'blue': '#1d4ed8', 'orange': '#ea580c', 'purple': '#7c3aed', 'red': '#dc2626', 'green': '#15803d', 'black': '#0b0f14', 'white': '#ffffff'}

def slide_html(raw, idx):
    lines = raw.split('\n')
    cls, style, size = ['slide'], '', 1.0
    first = lines[0].strip()
    m = re.fullmatch(r'::(.+)::', first)
    if m and not re.match(r'(right|note|demo|qr|http|background)\b', m.group(1)):
        for tok in m.group(1).split():
            if tok in ('center', 'title', 'wide'):
                cls.append(tok)
            elif tok.startswith('size='):
                size = float(tok[5:])
            elif tok.startswith('bg='):
                c = NAMED.get(tok[3:], tok[3:])
                style += f'background:{c};'
                if c.lower() in ('#0b1f3a', '#0b0f14', '#1d4ed8', '#7c3aed', '#dc2626', '#15803d', '#ea580c'):
                    cls.append('dark')
        lines = lines[1:]
    body = '\n'.join(lines)
    note = ''
    if '\n::note::' in '\n' + body:
        body, note = re.split(r'(?m)^::note::\s*$', body, maxsplit=1)
    parts = re.split(r'(?m)^::right(?:\s[^:]*)?::\s*$', body, maxsplit=1)
    if len(parts) == 2:
        inner = f'<div class="cols"><div>{block(parts[0])}</div><div>{block(parts[1])}</div></div>'
    else:
        inner = block(body)
    style += f'--size:{size};'
    return f'<section class="{" ".join(cls)}" style="{style}" data-i="{idx}">{inner}</section>', note.strip()

CSS = r'''
*{margin:0;box-sizing:border-box}
html,body{height:100%;background:#dfe6ec;overflow:hidden}
body{font-family:"Hiragino Sans","Hiragino Kaku Gothic ProN","Noto Sans JP","Yu Gothic",Meiryo,sans-serif;color:#334155}
:root{--ink:#0b1f3a;--ac:#0f8a86;--ac2:#0b6f6b;--line:#dbe4ea;--soft:#f1f5f8}
.stage{position:absolute;left:50%;top:50%;width:1920px;height:1080px;transform-origin:center center;background:#fff;box-shadow:0 10px 40px rgba(11,31,58,.15)}
section.slide{position:absolute;inset:0;padding:90px 130px 110px;display:none;flex-direction:column;justify-content:flex-start;font-size:calc(34px * var(--size,1));background:#fff}
section.slide.on{display:flex;animation:fade .45s ease-out both}
section.slide.on > *,section.slide.on .cols > div > *{animation:rise .5s ease-out both}
section.slide.on > *:nth-child(2),section.slide.on .cols > div > *:nth-child(2){animation-delay:.08s}
section.slide.on > *:nth-child(3),section.slide.on .cols > div > *:nth-child(3){animation-delay:.16s}
section.slide.on > *:nth-child(4){animation-delay:.24s}
section.slide.on li{animation:rise .45s ease-out both}
section.slide.on li:nth-child(2){animation-delay:.1s}section.slide.on li:nth-child(3){animation-delay:.2s}section.slide.on li:nth-child(4){animation-delay:.3s}section.slide.on li:nth-child(5){animation-delay:.4s}
section.slide.on tr{animation:rise .45s ease-out both}
section.slide.on tr:nth-child(2){animation-delay:.08s}section.slide.on tr:nth-child(3){animation-delay:.16s}section.slide.on tr:nth-child(4){animation-delay:.24s}section.slide.on tr:nth-child(5){animation-delay:.32s}section.slide.on tr:nth-child(6){animation-delay:.4s}
@keyframes fade{from{opacity:0}to{opacity:1}}
@keyframes rise{from{opacity:0;transform:translateY(14px)}to{opacity:1;transform:none}}
@media (prefers-reduced-motion:reduce){section.slide.on,section.slide.on *{animation:none!important}}
section.center{justify-content:center;align-items:center;text-align:center}
section.center p{font-size:calc(64px * var(--size,1));line-height:1.45;color:var(--ink);font-weight:700}
section.center p.anno{font-size:28px;font-weight:400;color:#64748b;margin-top:22px}
section.title{justify-content:center}
section.title h1{font-size:110px;color:var(--ink);line-height:1.15}
section.title p{font-size:44px;color:#475569;margin-top:26px}
section.title p:last-child{position:absolute;left:130px;bottom:80px;font-size:28px;color:#64748b}
section.dark{color:#cbd5e1}section.dark p,section.dark h1,section.dark h2{color:#fff}section.dark b{color:#5ad1c8}section.dark p.anno{color:#94a3b8}
section.wide{padding:60px 70px 80px}
h1{font-size:88px;color:var(--ink)}h2{font-size:56px;color:var(--ink);margin-bottom:30px;line-height:1.3}h3{font-size:36px;color:var(--ink);margin:16px 0 8px}
p{line-height:1.6;margin:10px 0}b{color:var(--ac2)}code{font-family:Menlo,monospace;font-size:.88em;background:#eef2f5;border-radius:6px;padding:0 8px}
p.anno{font-size:24px;color:#64748b;margin-top:18px}
ul,ol{padding-left:1.3em;margin:6px 0}li{line-height:1.6;margin:10px 0}li li{font-size:.9em;margin:4px 0}
table{border-collapse:collapse;width:100%;margin:6px 0 10px}th,td{border:2px solid var(--line);padding:16px 20px;font-size:30px;line-height:1.45;text-align:left;vertical-align:top}th{background:#eaf3f3;color:var(--ink)}
blockquote{font-size:50px;font-weight:700;color:var(--ink);line-height:1.55;border-left:0;background:var(--soft);border-radius:22px;padding:44px 56px;margin:0 0 10px}
section:has(> blockquote){justify-content:center}
pre{background:#0f1d2b;color:#e6eef5;border-radius:16px;padding:26px 32px;font-size:25px;line-height:1.6;overflow:hidden;font-family:Menlo,monospace;white-space:pre}
pre code{background:none;padding:0;font-size:1em}pre span{display:block}pre .hl{background:rgba(90,209,200,.18);color:#fff;border-radius:4px}pre .cmd{color:#8fe3b0}
figure{margin:0;flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;min-height:0}
figure img{max-width:100%;max-height:760px;object-fit:contain;border-radius:10px}
figcaption{font-size:22px;color:#64748b;margin-top:14px;text-align:center}
.cols{display:grid;grid-template-columns:1fr 1fr;gap:50px;flex:1;min-height:0}
.cols figure img{max-height:700px}
iframe.demo{flex:1;width:100%;border:2px solid var(--line);border-radius:16px;background:#fff}
#bar{position:fixed;left:0;top:0;height:5px;background:var(--ac);z-index:9;transition:width .3s}
#num{position:fixed;right:18px;bottom:12px;font-size:14px;color:#64748b;z-index:9;font-family:Menlo,monospace}
#notes{position:fixed;left:0;right:0;bottom:0;max-height:38vh;overflow:auto;background:rgba(11,31,58,.95);color:#fff;font-size:17px;line-height:1.7;padding:16px 26px;display:none;z-index:10;white-space:pre-wrap}
@media print{@page{size:1920px 1080px;margin:0}html,body{overflow:visible;background:#fff}.stage{position:static;transform:none!important;box-shadow:none}section.slide{position:relative;display:flex!important;width:1920px;height:1080px;page-break-after:always;animation:none!important}section.slide *{animation:none!important}#bar,#num,#notes{display:none!important}}
'''

JS = r'''
const ss=[...document.querySelectorAll('section.slide')];let i=0;
const stage=document.querySelector('.stage'),bar=document.getElementById('bar'),num=document.getElementById('num'),nt=document.getElementById('notes');
function fit(){const k=Math.min(innerWidth/1920,innerHeight/1080);stage.style.transform=`translate(-50%,-50%) scale(${k})`}
function go(n){i=Math.max(0,Math.min(ss.length-1,n));ss.forEach((s,j)=>s.classList.toggle('on',j==i));history.replaceState(null,'','#'+(i+1));bar.style.width=((i+1)/ss.length*100)+'%';num.textContent=(i+1)+' / '+ss.length;nt.textContent=NOTES[i]||'（メモなし）'}
addEventListener('keydown',e=>{if(e.target.closest&&e.target.closest('iframe'))return;
 if(['ArrowRight',' ','PageDown','Enter','j','l'].includes(e.key)){e.preventDefault();go(i+1)}
 else if(['ArrowLeft','PageUp','Backspace','k','h'].includes(e.key)){e.preventDefault();go(i-1)}
 else if(e.key=='Home')go(0);else if(e.key=='End')go(ss.length-1);
 else if(e.key=='p'||e.key=='P'||e.key=='n'||e.key=='N'){nt.style.display=nt.style.display=='block'?'none':'block'}});
addEventListener('click',e=>{if(e.target.closest('a,iframe,#notes'))return;go(e.clientX>innerWidth/3?i+1:i-1)});
let tx=null;addEventListener('touchstart',e=>{tx=e.touches[0].clientX},{passive:true});addEventListener('touchend',e=>{if(tx===null)return;const d=e.changedTouches[0].clientX-tx;if(Math.abs(d)>40)go(d<0?i+1:i-1);tx=null});
addEventListener('resize',fit);fit();go((parseInt(location.hash.slice(1))||1)-1);
'''

def main():
    fm, slides = parse(SRC)
    secs, notes = [], []
    for k, raw in enumerate(slides, 1):
        h, n = slide_html(raw, k)
        secs.append(h); notes.append(n)
    title = html.escape(fm.get('title', ''))
    desc = html.escape(fm.get('description', ''))
    doc = f'''<!DOCTYPE html>
<html lang="ja"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title}</title><meta name="description" content="{desc}"><meta name="author" content="{html.escape(fm.get('author', ''))}">
<meta property="og:title" content="{title}"><meta property="og:description" content="{desc}">
<style>{CSS}</style></head><body><div id="bar"></div><div class="stage">
{chr(10).join(secs)}
</div><div id="num"></div><div id="notes"></div>
<script>const NOTES={json.dumps(notes, ensure_ascii=False)};{JS}</script></body></html>'''
    open(OUT, 'w', encoding='utf-8').write(doc)
    print(f'{len(slides)} 枚 → {OUT}')

if __name__ == '__main__':
    main()
