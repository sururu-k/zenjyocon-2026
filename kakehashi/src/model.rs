//! データの形。JSON で受け渡す。

use serde::{Deserialize, Serialize};

use crate::merkle::Proof;

/// 発行元が公開する表。root だけが公開情報で、本文は手元にある。
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Section {
    pub id: String,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Published {
    pub publisher: String,
    pub version: String,
    pub root: String, // hex
}

/// ポリシーの一規則。「subject が <prefix> で始まる判断をするとき、required の節を先に参照せよ」。
/// required には {arg} が使え、subject の接頭辞より後ろの部分が入る。
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Rule {
    pub subject_prefix: String,
    pub required: Vec<String>,
}

/// ポリシーは価値の選択（柱17）。作者と理由を必ず持つ。
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Policy {
    pub author: String,
    pub reason: String,
    pub rules: Vec<Rule>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(tag = "kind")]
pub enum Event {
    /// 節を参照した。提出するのは節の id と本文のハッシュ元になった本文、所属の証明。
    Reference { section_id: String, text: String, proof: Proof, root: String },
    /// 判断した。
    Decision { subject: String },
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Trace {
    pub events: Vec<Event>,
}
