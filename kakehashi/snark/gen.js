// kakehashi の公開した SHA-256 の Merkle 木への所属を示す Groth16 回路と、入力を作る。
//   node gen.js <sections.json> <節の ID>   → membership.circom と input.json と expected.json を書く
// 葉と内部ノードの形は src/merkle.rs と同じ：葉 = SHA256(0x00 ‖ len(id) u64 BE ‖ id ‖ 本文)、
// 内部ノード = SHA256(0x01 ‖ 左 ‖ 右)、奇数個の段では末尾をそのまま持ち上げる。
const fs = require('fs');
const crypto = require('crypto');
const [, , sectionsPath, id] = process.argv;
const sections = JSON.parse(fs.readFileSync(sectionsPath, 'utf8'));
const index = sections.findIndex(s => s.id === id);
if (index < 0) { console.error('その節は表にない'); process.exit(2); }

const sha = (...parts) => crypto.createHash('sha256').update(Buffer.concat(parts)).digest();
const leafHash = s => {
  const idb = Buffer.from(s.id, 'utf8'); const len = Buffer.alloc(8); len.writeBigUInt64BE(BigInt(idb.length));
  return sha(Buffer.from([0]), len, idb, Buffer.from(s.text, 'utf8'));
};
let level = sections.map(leafHash);
const sizes = []; const path = [];
let idx = index;
while (level.length > 1) {
  sizes.push(level.length);
  const sib = idx ^ 1;
  path.push(sib < level.length ? level[sib] : Buffer.alloc(32)); // 持ち上げる段の兄弟は使われない
  const next = [];
  for (let i = 0; i < level.length; i += 2) next.push(i + 1 < level.length ? sha(Buffer.from([1]), level[i], level[i + 1]) : level[i]);
  level = next; idx >>= 1;
}
const root = level[0];
const D = sizes.length;
const n = sections.length;
const bits = b => [...b].flatMap(x => [7, 6, 5, 4, 3, 2, 1, 0].map(k => (x >> k) & 1));
const B = D + 1;

let c = `pragma circom 2.1.6;
include "node_modules/circomlib/circuits/sha256/sha256.circom";
include "node_modules/circomlib/circuits/bitify.circom";
include "node_modules/circomlib/circuits/comparators.circom";

// 節が ${n} 個の表（段の大きさ ${sizes.join(', ')}）への所属。どの節か（idx）と、葉・兄弟は秘密。
template Membership() {
    signal input leaf[256];
    signal input sib[${D}][256];
    signal input idx;
    signal output rootHi;
    signal output rootLo;

    for (var i = 0; i < 256; i++) { leaf[i] * (leaf[i] - 1) === 0; }
    for (var k = 0; k < ${D}; k++) { for (var i = 0; i < 256; i++) { sib[k][i] * (sib[k][i] - 1) === 0; } }

    component ib = Num2Bits(${B});
    ib.in <== idx;
    component lt = LessThan(${B});
    lt.in[0] <== idx;
    lt.in[1] <== ${n};
    lt.out === 1;

    signal cur[${D + 1}][256];
    for (var i = 0; i < 256; i++) { cur[0][i] <== leaf[i]; }
`;
for (let k = 0; k < D; k++) {
  const sz = sizes[k];
  let val = [];
  for (let j = k; j < B; j++) val.push(`ib.out[${j}] * ${2 ** (j - k)}`);
  c += `
    // 段 ${k}（大きさ ${sz}）
    signal left${k}[256]; signal right${k}[256]; signal skipd${k}[256];
    component h${k} = Sha256(520);
    for (var i = 0; i < 7; i++) { h${k}.in[i] <== 0; }
    h${k}.in[7] <== 1;
    for (var i = 0; i < 256; i++) {
        left${k}[i] <== cur[${k}][i] + ib.out[${k}] * (sib[${k}][i] - cur[${k}][i]);
        right${k}[i] <== sib[${k}][i] + ib.out[${k}] * (cur[${k}][i] - sib[${k}][i]);
        h${k}.in[8 + i] <== left${k}[i];
        h${k}.in[264 + i] <== right${k}[i];
    }
`;
  if (sz % 2 === 1) {
    c += `    component last${k} = IsEqual();
    last${k}.in[0] <== ${val.join(' + ')};
    last${k}.in[1] <== ${sz - 1};
    for (var i = 0; i < 256; i++) {
        skipd${k}[i] <== last${k}.out * (cur[${k}][i] - h${k}.out[i]);
        cur[${k + 1}][i] <== h${k}.out[i] + skipd${k}[i];
    }
`;
  } else {
    c += `    for (var i = 0; i < 256; i++) { skipd${k}[i] <== 0; cur[${k + 1}][i] <== h${k}.out[i]; }
`;
  }
}
c += `
    var hi = 0; var lo = 0;
    for (var i = 0; i < 128; i++) { hi += cur[${D}][i] * (1 << (127 - i)); lo += cur[${D}][128 + i] * (1 << (127 - i)); }
    rootHi <== hi;
    rootLo <== lo;
}

component main = Membership();
`;
fs.writeFileSync('membership.circom', c);
fs.writeFileSync('input.json', JSON.stringify({ leaf: bits(leafHash(sections[index])), sib: path.map(bits), idx: index }));
const hex = root.toString('hex');
fs.writeFileSync('expected.json', JSON.stringify({ root: hex, rootHi: BigInt('0x' + hex.slice(0, 32)).toString(), rootLo: BigInt('0x' + hex.slice(32)).toString(), n, depth: D }, null, 1));
console.log(`節 ${n} 個、深さ ${D}、root ${hex}`);
