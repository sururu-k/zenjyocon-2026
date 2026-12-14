//! kakehashi-zk：検証器を zkVM の中で動かし、実行の証明（receipt）を作る／確かめる。
//!
//!   kakehashi-zk prove  <published.json> <policy.json> <trace.json> <receipt.json>
//!   kakehashi-zk prove-groth16 （同じ引数。Groth16 に包み直す。Docker が要る）
//!   kakehashi-zk verify <receipt.json>
//!
//! verify は、ログもポリシーも見ずに、receipt と image ID（検証器のプログラムの指紋）だけで確かめる。
use std::time::Instant;

use kakehashi::claim::Claim;
use methods::{CHECK_GUEST_ELF, CHECK_GUEST_ID};
use risc0_zkvm::{default_prover, ExecutorEnv, ProverOpts, Receipt};

fn image_id_hex() -> String {
    CHECK_GUEST_ID.iter().map(|w| format!("{:08x}", w)).collect()
}

fn show(claim: &Claim) {
    println!("主張（公開される journal）：");
    println!("  表の root            {}", claim.published_root);
    println!("  ポリシーの指紋       {}", claim.policy_fingerprint);
    println!("  ログの SHA-256       {}", claim.trace_sha256);
    println!(
        "  判断 {} 件：満たす {}、未参照 {}、棄権 {}",
        claim.decisions, claim.satisfied, claim.not_referenced, claim.abstain
    );
}

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::filter::EnvFilter::from_default_env())
        .init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some(mode @ ("prove" | "prove-groth16")) if args.len() == 5 => {
            let read = |p: &str| std::fs::read(p).unwrap_or_else(|e| panic!("{p}: {e}"));
            let env = ExecutorEnv::builder()
                .write(&read(&args[1])).unwrap()
                .write(&read(&args[2])).unwrap()
                .write(&read(&args[3])).unwrap()
                .build().unwrap();
            let t = Instant::now();
            let info = default_prover()
                .prove_with_opts(env, CHECK_GUEST_ELF, &if mode == "prove" { ProverOpts::succinct() } else { ProverOpts::groth16() })
                .expect("証明の生成に失敗");
            let secs = t.elapsed().as_secs_f64();
            let receipt = info.receipt;
            receipt.verify(CHECK_GUEST_ID).expect("作った証明が検証に通らない");
            let json = serde_json::to_vec(&receipt).unwrap();
            std::fs::write(&args[4], &json).unwrap();
            let claim: Claim = receipt.journal.decode().unwrap();
            show(&claim);
            println!("証明：receipt {} バイト（{}）、生成 {:.1} 秒、実行 {} サイクル（ユーザー）",
                json.len(), if mode == "prove" { "succinct" } else { "Groth16" }, secs, info.stats.user_cycles);
            if let Ok(g) = receipt.inner.groth16() {
                println!("Groth16 の seal：{} バイト（Ethereum の検証コントラクトに渡す本体）", g.seal.len());
                println!("seal {}", hex::encode(&g.seal));
                println!("journal の SHA-256 {}", hex::encode(risc0_zkvm::sha::Digest::from(<risc0_zkvm::sha::Impl as risc0_zkvm::sha::Sha256>::hash_bytes(&receipt.journal.bytes).as_bytes().try_into().map(|b: [u8;32]| b).unwrap()).as_bytes()));
            }
            println!("image ID（検証器のプログラムの指紋）{}", image_id_hex());
        }
        Some("verify") if args.len() == 2 => {
            let bytes = std::fs::read(&args[1]).expect("receipt が読めない");
            let receipt: Receipt = serde_json::from_slice(&bytes).expect("receipt の形が違う");
            let t = Instant::now();
            match receipt.verify(CHECK_GUEST_ID) {
                Ok(()) => {
                    let claim: Claim = receipt.journal.decode().unwrap();
                    show(&claim);
                    println!("検証：通った（{:.3} 秒）。この主張は、image ID {} の検証器が実際に計算した結果である。",
                        t.elapsed().as_secs_f64(), image_id_hex());
                    println!("示していないこと：ログが実際の処理と一致し抜けがないこと、ポリシーと資料の中身が正しいこと。");
                }
                Err(e) => {
                    eprintln!("検証：通らなかった（{e}）");
                    std::process::exit(1);
                }
            }
        }
        _ => {
            eprintln!("使い方：kakehashi-zk prove <published> <policy> <trace> <receipt.json> | verify <receipt.json>");
            std::process::exit(2);
        }
    }
}
