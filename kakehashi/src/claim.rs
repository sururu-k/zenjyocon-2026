//! zkVM などで外に出す「主張」。ログの中身（節の ID、判断の名前）は出さず、件数だけを出す。
//! 主張：「ハッシュが trace_sha256 のログを、root と指紋で決まる表とポリシーで確かめたら、各結果がこの件数だった」。

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::check::{Outcome, check, policy_fingerprint};
use crate::model::{Policy, Published, Trace};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub published_root: String,
    pub policy_fingerprint: String,
    pub trace_sha256: String,
    pub decisions: u32,
    pub satisfied: u32,
    pub not_referenced: u32,
    pub abstain: u32,
}

/// 三つの JSON を受け取り、検証して主張を作る。JSON が読めなければ None。
pub fn claim_from_json(published: &[u8], policy: &[u8], trace: &[u8]) -> Option<Claim> {
    let published: Published = serde_json::from_slice(published).ok()?;
    let policy: Policy = serde_json::from_slice(policy).ok()?;
    let trace_digest = hex::encode(Sha256::digest(trace));
    let trace: Trace = serde_json::from_slice(trace).ok()?;
    let report = check(&published, &policy, &trace);
    let count = |o: Outcome| report.decisions.iter().filter(|d| d.outcome == o).count() as u32;
    Some(Claim {
        published_root: published.root.clone(),
        policy_fingerprint: policy_fingerprint(&policy),
        trace_sha256: trace_digest,
        decisions: report.decisions.len() as u32,
        satisfied: count(Outcome::Satisfied),
        not_referenced: count(Outcome::NotReferenced),
        abstain: count(Outcome::Abstain),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(p: &str) -> Vec<u8> {
        std::fs::read(format!("{}/examples/{p}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    #[test]
    fn good_and_missing() {
        let (pb, po) = (read("published.json"), read("policy.json"));
        let g = claim_from_json(&pb, &po, &read("trace_good.json")).unwrap();
        assert_eq!((g.satisfied, g.not_referenced, g.abstain), (g.decisions, 0, 0));
        let m = claim_from_json(&pb, &po, &read("trace_missing.json")).unwrap();
        assert!(m.not_referenced >= 1);
        assert_ne!(g.trace_sha256, m.trace_sha256);
    }
}
