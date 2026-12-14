//! 検証器の芯。ログを先頭から順に見て、判断ごとに「求められた節を先に参照したか」を確かめる。
//! 結果は三つに分ける：機械が閉じた事実、人間が議論する前提、棄権（証拠が足りない）。

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::merkle::{self, Hash};
use crate::model::{Event, Policy, Published, Trace};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "outcome")]
pub enum Outcome {
    /// 求められた節をすべて、判断より前に、公式の表への所属を証明して参照している。
    Satisfied,
    /// ログ上、求められた節が判断より前に参照されていない（ログが完全であるという前提のもとで）。
    NotReferenced,
    /// 機械は決められない。理由を返す。
    Abstain,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DecisionVerdict {
    pub index: usize,
    pub subject: String,
    pub outcome: Outcome,
    pub missing: Vec<String>,
    pub abstain_reasons: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Report {
    pub policy_author: String,
    pub policy_reason: String,
    pub policy_fingerprint: String,
    pub published_root: String,
    pub published_by: String,
    pub decisions: Vec<DecisionVerdict>,
}

pub fn policy_fingerprint(p: &Policy) -> String {
    let bytes = serde_json::to_vec(p).expect("policy serializes");
    hex::encode(Sha256::digest(bytes))
}

fn parse_root(s: &str) -> Option<Hash> {
    hex::decode(s).ok()?.try_into().ok()
}

/// 規則の required を展開する。subject_prefix より後ろの文字列を {arg} に入れる。
fn expand(required: &[String], arg: &str) -> Vec<String> {
    required.iter().map(|r| r.replace("{arg}", arg)).collect()
}

pub fn check(published: &Published, policy: &Policy, trace: &Trace) -> Report {
    let root = parse_root(&published.root);
    // 検証に通った参照（節の id）と、通らなかった参照（理由つき）
    let mut valid: HashSet<String> = HashSet::new();
    let mut bad: HashMap<String, Vec<String>> = HashMap::new();
    let mut decisions = Vec::new();

    for ev in &trace.events {
        match ev {
            Event::Reference { section_id, text, proof, root: ev_root } => {
                let Some(root) = root else {
                    bad.entry(section_id.clone()).or_default().push("公開された root が読めない".into());
                    continue;
                };
                if ev_root != &published.root {
                    bad.entry(section_id.clone())
                        .or_default()
                        .push("参照時の root が、発行元が公開した root と違う（古い版、または別の表）".into());
                    continue;
                }
                let leaf = merkle::leaf_hash(section_id, text);
                if merkle::verify(&root, &leaf, proof) {
                    valid.insert(section_id.clone());
                } else {
                    bad.entry(section_id.clone())
                        .or_default()
                        .push("表への所属が証明できない（本文が公式の表にない）".into());
                }
            }
            Event::Decision { subject } => {
                let index = decisions.len();
                let mut missing = Vec::new();
                let mut abstain_reasons = Vec::new();
                let matched: Vec<_> =
                    policy.rules.iter().filter(|r| subject.starts_with(&r.subject_prefix)).collect();
                if matched.is_empty() {
                    abstain_reasons.push("このポリシーに、この判断に当てはまる規則がない".into());
                }
                for rule in matched {
                    let arg = &subject[rule.subject_prefix.len()..];
                    for need in expand(&rule.required, arg) {
                        if valid.contains(&need) {
                            continue;
                        }
                        match bad.get(&need) {
                            Some(reasons) => {
                                for r in reasons {
                                    abstain_reasons.push(format!("{need}：{r}"));
                                }
                            }
                            None => missing.push(need),
                        }
                    }
                }
                let outcome = if !missing.is_empty() {
                    Outcome::NotReferenced
                } else if !abstain_reasons.is_empty() {
                    Outcome::Abstain
                } else {
                    Outcome::Satisfied
                };
                decisions.push(DecisionVerdict { index, subject: subject.clone(), outcome, missing, abstain_reasons });
            }
        }
    }

    Report {
        policy_author: policy.author.clone(),
        policy_reason: policy.reason.clone(),
        policy_fingerprint: policy_fingerprint(policy),
        published_root: published.root.clone(),
        published_by: format!("{}（{}）", published.publisher, published.version),
        decisions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::merkle::{Tree, leaf_hash};
    use crate::model::{Rule, Section};

    struct Fx {
        published: Published,
        policy: Policy,
        sections: Vec<Section>,
        tree: Tree,
    }

    fn fx() -> Fx {
        let sections: Vec<Section> = ["aoba/contra", "aoba/inter", "kiri/contra", "kiri/inter"]
            .iter()
            .map(|id| Section { id: id.to_string(), text: format!("本文 {id}") })
            .collect();
        let tree = Tree::new(sections.iter().map(|s| leaf_hash(&s.id, &s.text)).collect());
        let published = Published {
            publisher: "架空製薬".into(),
            version: "2026-12".into(),
            root: hex::encode(tree.root()),
        };
        let policy = Policy {
            author: "テスト".into(),
            reason: "テスト".into(),
            rules: vec![Rule {
                subject_prefix: "prescribe:".into(),
                required: vec!["{arg}/contra".into(), "{arg}/inter".into()],
            }],
        };
        Fx { published, policy, sections, tree }
    }

    fn reference(f: &Fx, i: usize) -> Event {
        let s = &f.sections[i];
        Event::Reference {
            section_id: s.id.clone(),
            text: s.text.clone(),
            proof: f.tree.prove(i),
            root: f.published.root.clone(),
        }
    }

    fn decide(s: &str) -> Event {
        Event::Decision { subject: s.into() }
    }

    #[test]
    fn satisfied_when_both_sections_are_referenced_before() {
        let f = fx();
        let t = Trace { events: vec![reference(&f, 0), reference(&f, 1), decide("prescribe:aoba")] };
        let r = check(&f.published, &f.policy, &t);
        assert_eq!(r.decisions[0].outcome, Outcome::Satisfied);
    }

    #[test]
    fn not_referenced_when_order_is_wrong() {
        let f = fx();
        // 判断のあとに参照しても、判断の前に見たことにはならない
        let t = Trace { events: vec![decide("prescribe:aoba"), reference(&f, 0), reference(&f, 1)] };
        let r = check(&f.published, &f.policy, &t);
        assert_eq!(r.decisions[0].outcome, Outcome::NotReferenced);
        assert_eq!(r.decisions[0].missing.len(), 2);
    }

    #[test]
    fn other_drug_sections_do_not_count() {
        let f = fx();
        let t = Trace { events: vec![reference(&f, 2), reference(&f, 3), decide("prescribe:aoba")] };
        assert_eq!(check(&f.published, &f.policy, &t).decisions[0].outcome, Outcome::NotReferenced);
    }

    #[test]
    fn forged_text_abstains() {
        let f = fx();
        let mut forged = reference(&f, 0);
        if let Event::Reference { text, .. } = &mut forged {
            *text = "改ざんした禁忌".into();
        }
        let t = Trace { events: vec![forged, reference(&f, 1), decide("prescribe:aoba")] };
        let r = check(&f.published, &f.policy, &t);
        assert_eq!(r.decisions[0].outcome, Outcome::Abstain);
        assert!(r.decisions[0].abstain_reasons[0].contains("所属が証明できない"));
    }

    #[test]
    fn stale_root_abstains() {
        let f = fx();
        let mut old = reference(&f, 0);
        if let Event::Reference { root, .. } = &mut old {
            *root = "00".repeat(32);
        }
        let t = Trace { events: vec![old, reference(&f, 1), decide("prescribe:aoba")] };
        assert_eq!(check(&f.published, &f.policy, &t).decisions[0].outcome, Outcome::Abstain);
    }

    #[test]
    fn decision_without_rule_abstains() {
        let f = fx();
        let t = Trace { events: vec![decide("discharge:aoba")] };
        assert_eq!(check(&f.published, &f.policy, &t).decisions[0].outcome, Outcome::Abstain);
    }

    #[test]
    fn missing_wins_over_abstain() {
        // 一方が未参照、もう一方が不明のとき、未参照という事実は消えない
        let f = fx();
        let mut forged = reference(&f, 0);
        if let Event::Reference { text, .. } = &mut forged {
            *text = "x".into();
        }
        let t = Trace { events: vec![forged, decide("prescribe:aoba")] };
        let r = check(&f.published, &f.policy, &t);
        assert_eq!(r.decisions[0].outcome, Outcome::NotReferenced);
        assert_eq!(r.decisions[0].missing, vec!["aoba/inter".to_string()]);
        assert_eq!(r.decisions[0].abstain_reasons.len(), 1);
    }

    #[test]
    fn each_decision_is_checked_independently_and_in_order() {
        let f = fx();
        let t = Trace {
            events: vec![
                reference(&f, 0),
                reference(&f, 1),
                decide("prescribe:aoba"),
                decide("prescribe:kiri"),
            ],
        };
        let r = check(&f.published, &f.policy, &t);
        assert_eq!(r.decisions[0].outcome, Outcome::Satisfied);
        assert_eq!(r.decisions[1].outcome, Outcome::NotReferenced);
    }
}
