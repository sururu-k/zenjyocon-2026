//! 前提の受け入れ台帳と、検査器の版の記録。
//! ハッシュを鎖にして、あとから書き換えたことが分かるようにする。
//! 鎖の先頭（head）を公開すれば、台帳の状態をある時点に固定できる（ブロックチェーンに載せる場合も head だけ）。

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "type")]
pub enum Kind {
    /// 前提を、誰が、何を根拠に受け入れたか。
    Accept { premise_id: String, by: String, basis: String },
    /// 受け入れの取り消し。
    Revoke { premise_id: String, by: String, basis: String },
    /// 使った検査器・証明系の版。
    Checker { name: String, version: String, known_issues: String },
    /// ポリシーを誰が選んだか。
    Policy { fingerprint: String, author: String, reason: String },
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entry {
    pub seq: u64,
    pub at: String,
    pub prev: String,
    pub kind: Kind,
    pub hash: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Ledger {
    pub entries: Vec<Entry>,
}

fn entry_hash(seq: u64, at: &str, prev: &str, kind: &Kind) -> String {
    let body = serde_json::to_vec(&(seq, at, prev, kind)).expect("serializes");
    hex::encode(Sha256::digest(body))
}

impl Ledger {
    pub fn head(&self) -> String {
        self.entries.last().map(|e| e.hash.clone()).unwrap_or_else(|| "0".repeat(64))
    }

    pub fn append(&mut self, at: &str, kind: Kind) {
        let seq = self.entries.len() as u64;
        let prev = self.head();
        let hash = entry_hash(seq, at, &prev, &kind);
        self.entries.push(Entry { seq, at: at.to_string(), prev, kind, hash });
    }

    /// 鎖が壊れていないか。壊れていれば最初に壊れた seq を返す。
    pub fn verify_chain(&self) -> Result<(), u64> {
        let mut prev = "0".repeat(64);
        for (i, e) in self.entries.iter().enumerate() {
            if e.seq != i as u64 || e.prev != prev || e.hash != entry_hash(e.seq, &e.at, &e.prev, &e.kind) {
                return Err(i as u64);
            }
            prev = e.hash.clone();
        }
        Ok(())
    }

    /// 前提の現在の状態。最後の Accept / Revoke が効く。
    pub fn status(&self, premise_id: &str) -> Status {
        let mut st = Status::NotAccepted;
        for e in &self.entries {
            match &e.kind {
                Kind::Accept { premise_id: p, by, basis } if p == premise_id => {
                    st = Status::Accepted { by: by.clone(), basis: basis.clone(), at: e.at.clone() }
                }
                Kind::Revoke { premise_id: p, by, .. } if p == premise_id => {
                    st = Status::Revoked { by: by.clone(), at: e.at.clone() }
                }
                _ => {}
            }
        }
        st
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    NotAccepted,
    Accepted { by: String, basis: String, at: String },
    Revoked { by: String, at: String },
}

/// 機械が閉じない前提。人間が受け入れるかどうかを選ぶ。設計の「保証しないこと」と同じ内容。
pub const PREMISES: &[(&str, &str)] = &[
    ("rule-is-right", "ポリシーのルールそのものが正しい（何を先に読むべきかは価値の選択）"),
    ("use-is-right", "読んだ内容を、判断に正しく使った（モデルの推論は観測するもので、証明の対象ではない）"),
    ("table-is-right", "発行元の表の中身（資料の本文）が正しい"),
    ("log-is-complete", "ログが実際の処理と一致していて、抜けがない（記録の境界を運用する人への信頼）"),
    ("hash-is-collision-resistant", "SHA-256 は衝突を見つけられない（Merkle 木の健全性の前提）"),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn accept(l: &mut Ledger, id: &str, by: &str) {
        l.append("2026-12-14", Kind::Accept { premise_id: id.into(), by: by.into(), basis: "根拠".into() });
    }

    #[test]
    fn chain_verifies_and_detects_tampering() {
        let mut l = Ledger::default();
        accept(&mut l, "rule-is-right", "委員会");
        accept(&mut l, "table-is-right", "薬剤部");
        assert_eq!(l.verify_chain(), Ok(()));
        l.entries[0].kind = Kind::Accept { premise_id: "rule-is-right".into(), by: "別の人".into(), basis: "x".into() };
        assert_eq!(l.verify_chain(), Err(0));
    }

    #[test]
    fn deleting_an_entry_is_detected() {
        let mut l = Ledger::default();
        for i in 0..3 {
            accept(&mut l, &format!("p{i}"), "a");
        }
        l.entries.remove(1);
        assert!(l.verify_chain().is_err());
    }

    #[test]
    fn revoke_wins_if_later_and_reaccept_wins_after() {
        let mut l = Ledger::default();
        accept(&mut l, "p", "a");
        assert!(matches!(l.status("p"), Status::Accepted { .. }));
        l.append("t", Kind::Revoke { premise_id: "p".into(), by: "b".into(), basis: "x".into() });
        assert!(matches!(l.status("p"), Status::Revoked { .. }));
        accept(&mut l, "p", "c");
        assert!(matches!(l.status("p"), Status::Accepted { by, .. } if by == "c"));
    }

    #[test]
    fn unknown_premise_is_not_accepted() {
        assert_eq!(Ledger::default().status("zzz"), Status::NotAccepted);
    }
}
