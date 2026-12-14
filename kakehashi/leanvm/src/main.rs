//! leanVM で「公開された表に含まれる、ある節」の所属を、どの節かを明かさずに証明する。
//!
//! 葉は kakehashi と同じ（節ごとの SHA-256 の葉ハッシュ）。その上に、leanVM が得意な Keccak で木を組む
//! （内部ノード = keccak256::hash_pair(左, 右)、葉の数は 2 の冪まで 0 で埋める）。
//! leanVM の中では、hint で受け取った葉と兄弟と向きから root を計算し、公開入力の root と一致させる。
//! 公開入力は Keccak 木の root だけ。ただし leanVM はゼロ知識ではなく、証明のバイト列からどの葉かが特定できる（README 参照）。
//!
//!   kakehashi-leanvm <sections.json> <節の ID>
use std::time::Instant;

use isa::Program;
use kakehashi::merkle::leaf_hash;
use kakehashi::model::Section;
use lean_vm_core::cpu::{from_scalar, prove, verify};
use primitives::field::F192;

type H = [u8; 32];

fn cells(h: &H) -> Vec<F192> {
    fiat_shamir_prover::merkle::hash_to_scalars::<verifier::E>(h).map(from_scalar).to_vec()
}

/// 深さ `depth` の所属確認プログラム（zkDSL）。
fn program_source(depth: usize) -> String {
    let mut s = String::from("from snark_lib import *\n\n\ndef main():\n    h0 = StackBuf(2)\n    hint_witness(h0, \"leaf\")\n");
    for i in 0..depth {
        let j = i + 1;
        s += &format!(
            "    s{i} = StackBuf(2)\n    hint_witness(s{i}, \"sib\")\n    d{i} = hint_witness(\"dir\")\n    dd{i} = d{i} * d{i}\n    assert dd{i} == d{i}\n    l{i} = StackBuf(2)\n    r{i} = StackBuf(2)\n"
        );
        for k in 0..2 {
            // d = 0 なら (今, 兄弟)、d = 1 なら (兄弟, 今)。+ は XOR なので、選択は 今 + d·(今 + 兄弟)。
            s += &format!("    l{i}[{k}] = h{i}[{k}] + d{i} * (h{i}[{k}] + s{i}[{k}])\n");
            s += &format!("    r{i}[{k}] = s{i}[{k}] + d{i} * (h{i}[{k}] + s{i}[{k}])\n");
        }
        s += &format!("    h{j} = StackBuf(2)\n    keccak(l{i}, r{i}, h{j})\n");
    }
    s += &format!("    p = GEN ** 0\n    p[1] = h{depth}[0]\n    p[GEN] = h{depth}[1]\n    return\n");
    s
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 {
        eprintln!("使い方：kakehashi-leanvm <sections.json> <節の ID>");
        std::process::exit(2);
    }
    let sections: Vec<Section> = serde_json::from_slice(&std::fs::read(&args[0]).unwrap()).unwrap();
    let index = sections.iter().position(|s| s.id == args[1]).expect("その節は表にない");

    // Keccak 木を組む（葉は kakehashi の SHA-256 の葉ハッシュ）。
    let mut level: Vec<H> = sections.iter().map(|s| leaf_hash(&s.id, &s.text)).collect();
    level.resize(level.len().next_power_of_two().max(2), [0u8; 32]);
    let depth = level.len().trailing_zeros() as usize;
    let mut path = Vec::new(); // (兄弟, 向き)
    let mut idx = index;
    while level.len() > 1 {
        path.push((level[idx ^ 1], idx & 1));
        level = level.chunks(2).map(|p| keccak256::hash_pair(&p[0], &p[1])).collect();
        idx /= 2;
    }
    let root = level[0];
    println!("節 {} 個、Keccak 木の深さ {depth}、root {}", sections.len(), hex::encode(root));

    let src = program_source(depth);
    let ast = zkdsl_compiler::parse(&src).expect("zkDSL が読めない");
    let program = Program::new(zkdsl_compiler::compile(&ast)).expect("プログラムが組めない");

    let witness_for = |leaf: &H, path: &[(H, usize)]| -> Vec<(String, Vec<Vec<F192>>)> {
        vec![
            ("leaf".into(), vec![cells(leaf)]),
            ("sib".into(), path.iter().map(|(s, _)| cells(s)).collect()),
            ("dir".into(), path.iter().map(|(_, d)| vec![if *d == 1 { F192::ONE } else { F192::ZERO }]).collect()),
        ]
    };
    let public: [F192; 2] = cells(&root).try_into().unwrap();
    let leaf = leaf_hash(&sections[index].id, &sections[index].text);

    let t = Instant::now();
    let (proof, _stats) = prove(&program, &witness_for(&leaf, &path), public, 1).expect("証明が作れない");
    let prove_s = t.elapsed().as_secs_f64();
    let t = Instant::now();
    verify(&program, &public, &proof).expect("検証に通らない");
    println!(
        "証明：{} バイト、生成 {:.3} 秒、検証 {:.4} 秒。公開されるのは root だけで、どの節かは出ない。",
        proof.len(), prove_s, t.elapsed().as_secs_f64()
    );

    // 表にない葉（本文を一文字変えた節）では、証明が作れないこと。
    let mut forged = sections[index].text.clone();
    forged.push('。');
    let bad = leaf_hash(&sections[index].id, &forged);
    match prove(&program, &witness_for(&bad, &path), public, 1) {
        Ok((p, _)) => {
            let ok = verify(&program, &public, &p).is_ok();
            println!("改ざん：本文を変えた節でも証明ができてしまった（検証 {}）。", if ok { "通った" } else { "通らない" });
            std::process::exit(1);
        }
        Err(e) => println!("改ざん：本文を一文字変えた節では、証明が作れない（{e:?}）。"),
    }
}
