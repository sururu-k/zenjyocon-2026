//! zkVM の中で、kakehashi の検証器（src/check.rs）をそのまま動かす。
//! 入力：公開された表（root）、ポリシー、ログの三つの JSON（秘密の入力）。
//! 出力（journal、公開）：主張 Claim。ログの中身は出さない。
use risc0_zkvm::guest::env;

fn main() {
    let published: Vec<u8> = env::read();
    let policy: Vec<u8> = env::read();
    let trace: Vec<u8> = env::read();
    let claim = kakehashi::claim::claim_from_json(&published, &policy, &trace)
        .expect("入力の JSON が読めない");
    env::commit(&claim);
}
