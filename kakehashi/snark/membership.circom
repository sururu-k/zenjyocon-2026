pragma circom 2.1.6;
include "node_modules/circomlib/circuits/sha256/sha256.circom";
include "node_modules/circomlib/circuits/bitify.circom";
include "node_modules/circomlib/circuits/comparators.circom";

// 節が 9 個の表（段の大きさ 9, 5, 3, 2）への所属。どの節か（idx）と、葉・兄弟は秘密。
template Membership() {
    signal input leaf[256];
    signal input sib[4][256];
    signal input idx;
    signal output rootHi;
    signal output rootLo;

    for (var i = 0; i < 256; i++) { leaf[i] * (leaf[i] - 1) === 0; }
    for (var k = 0; k < 4; k++) { for (var i = 0; i < 256; i++) { sib[k][i] * (sib[k][i] - 1) === 0; } }

    component ib = Num2Bits(5);
    ib.in <== idx;
    component lt = LessThan(5);
    lt.in[0] <== idx;
    lt.in[1] <== 9;
    lt.out === 1;

    signal cur[5][256];
    for (var i = 0; i < 256; i++) { cur[0][i] <== leaf[i]; }

    // 段 0（大きさ 9）
    signal left0[256]; signal right0[256]; signal skipd0[256];
    component h0 = Sha256(520);
    for (var i = 0; i < 7; i++) { h0.in[i] <== 0; }
    h0.in[7] <== 1;
    for (var i = 0; i < 256; i++) {
        left0[i] <== cur[0][i] + ib.out[0] * (sib[0][i] - cur[0][i]);
        right0[i] <== sib[0][i] + ib.out[0] * (cur[0][i] - sib[0][i]);
        h0.in[8 + i] <== left0[i];
        h0.in[264 + i] <== right0[i];
    }
    component last0 = IsEqual();
    last0.in[0] <== ib.out[0] * 1 + ib.out[1] * 2 + ib.out[2] * 4 + ib.out[3] * 8 + ib.out[4] * 16;
    last0.in[1] <== 8;
    for (var i = 0; i < 256; i++) {
        skipd0[i] <== last0.out * (cur[0][i] - h0.out[i]);
        cur[1][i] <== h0.out[i] + skipd0[i];
    }

    // 段 1（大きさ 5）
    signal left1[256]; signal right1[256]; signal skipd1[256];
    component h1 = Sha256(520);
    for (var i = 0; i < 7; i++) { h1.in[i] <== 0; }
    h1.in[7] <== 1;
    for (var i = 0; i < 256; i++) {
        left1[i] <== cur[1][i] + ib.out[1] * (sib[1][i] - cur[1][i]);
        right1[i] <== sib[1][i] + ib.out[1] * (cur[1][i] - sib[1][i]);
        h1.in[8 + i] <== left1[i];
        h1.in[264 + i] <== right1[i];
    }
    component last1 = IsEqual();
    last1.in[0] <== ib.out[1] * 1 + ib.out[2] * 2 + ib.out[3] * 4 + ib.out[4] * 8;
    last1.in[1] <== 4;
    for (var i = 0; i < 256; i++) {
        skipd1[i] <== last1.out * (cur[1][i] - h1.out[i]);
        cur[2][i] <== h1.out[i] + skipd1[i];
    }

    // 段 2（大きさ 3）
    signal left2[256]; signal right2[256]; signal skipd2[256];
    component h2 = Sha256(520);
    for (var i = 0; i < 7; i++) { h2.in[i] <== 0; }
    h2.in[7] <== 1;
    for (var i = 0; i < 256; i++) {
        left2[i] <== cur[2][i] + ib.out[2] * (sib[2][i] - cur[2][i]);
        right2[i] <== sib[2][i] + ib.out[2] * (cur[2][i] - sib[2][i]);
        h2.in[8 + i] <== left2[i];
        h2.in[264 + i] <== right2[i];
    }
    component last2 = IsEqual();
    last2.in[0] <== ib.out[2] * 1 + ib.out[3] * 2 + ib.out[4] * 4;
    last2.in[1] <== 2;
    for (var i = 0; i < 256; i++) {
        skipd2[i] <== last2.out * (cur[2][i] - h2.out[i]);
        cur[3][i] <== h2.out[i] + skipd2[i];
    }

    // 段 3（大きさ 2）
    signal left3[256]; signal right3[256]; signal skipd3[256];
    component h3 = Sha256(520);
    for (var i = 0; i < 7; i++) { h3.in[i] <== 0; }
    h3.in[7] <== 1;
    for (var i = 0; i < 256; i++) {
        left3[i] <== cur[3][i] + ib.out[3] * (sib[3][i] - cur[3][i]);
        right3[i] <== sib[3][i] + ib.out[3] * (cur[3][i] - sib[3][i]);
        h3.in[8 + i] <== left3[i];
        h3.in[264 + i] <== right3[i];
    }
    for (var i = 0; i < 256; i++) { skipd3[i] <== 0; cur[4][i] <== h3.out[i]; }

    var hi = 0; var lo = 0;
    for (var i = 0; i < 128; i++) { hi += cur[4][i] * (1 << (127 - i)); lo += cur[4][128 + i] * (1 << (127 - i)); }
    rootHi <== hi;
    rootLo <== lo;
}

component main = Membership();
