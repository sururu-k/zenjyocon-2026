//! 例の一式を作る。薬も資料も架空。本物の医療情報は使わない。

use crate::merkle::{Tree, leaf_hash};
use crate::model::*;

pub fn sections() -> Vec<Section> {
    let drugs = [
        ("aoba", "架空薬アオバ", "腎機能が高度に低下している人には用いない", "架空薬キリとの併用で血圧が下がりすぎることがある"),
        ("kiri", "架空薬キリ", "妊娠している人には用いない", "架空薬アオバとの併用で血圧が下がりすぎることがある"),
        ("sora", "架空薬ソラ", "この成分に過敏症の既往がある人には用いない", "他の薬との相互作用は報告されていない"),
    ];
    let mut v = Vec::new();
    for (id, name, contra, inter) in drugs {
        v.push(Section { id: format!("{id}/contraindications"), text: format!("{name}の禁忌：{contra}") });
        v.push(Section { id: format!("{id}/interactions"), text: format!("{name}の相互作用：{inter}") });
        v.push(Section { id: format!("{id}/dosage"), text: format!("{name}の用法：1 日 1 回") });
    }
    v
}

pub fn tree(sections: &[Section]) -> Tree {
    Tree::new(sections.iter().map(|s| leaf_hash(&s.id, &s.text)).collect())
}

pub fn published(sections: &[Section]) -> Published {
    Published {
        publisher: "架空製薬".into(),
        version: "添付文書 2026-12 版".into(),
        root: hex::encode(tree(sections).root()),
    }
}

pub fn policy() -> Policy {
    Policy {
        author: "架空病院 薬事委員会".into(),
        reason: "処方の前に、その薬の禁忌と相互作用を必ず確認する。確認したことを、あとで第三者が資料の中身を見ずに確かめられるようにする".into(),
        rules: vec![Rule {
            subject_prefix: "prescribe:".into(),
            required: vec!["{arg}/contraindications".into(), "{arg}/interactions".into()],
        }],
    }
}

fn find(sections: &[Section], id: &str) -> usize {
    sections.iter().position(|s| s.id == id).expect("section exists")
}

pub fn reference(sections: &[Section], tree: &Tree, root: &str, id: &str) -> Event {
    let i = find(sections, id);
    Event::Reference {
        section_id: id.into(),
        text: sections[i].text.clone(),
        proof: tree.prove(i),
        root: root.into(),
    }
}

pub struct Traces {
    pub good: Trace,
    pub missing: Trace,
    pub forged: Trace,
    pub stale: Trace,
    pub order: Trace,
}

pub fn traces(sections: &[Section]) -> Traces {
    let t = tree(sections);
    let root = hex::encode(t.root());
    let r = |id: &str| reference(sections, &t, &root, id);
    let d = |s: &str| Event::Decision { subject: s.into() };

    let good = Trace {
        events: vec![
            r("aoba/contraindications"),
            r("aoba/interactions"),
            d("prescribe:aoba"),
        ],
    };
    // 禁忌は見たが、相互作用を見ずに処方した
    let missing = Trace { events: vec![r("kiri/contraindications"), d("prescribe:kiri")] };
    // 禁忌の本文を書き換えて「読んだ」ことにした
    let mut forged_ref = r("sora/contraindications");
    if let Event::Reference { text, .. } = &mut forged_ref {
        *text = "架空薬ソラの禁忌：なし".into();
    }
    let forged = Trace { events: vec![forged_ref, r("sora/interactions"), d("prescribe:sora")] };
    // 古い版の表を見て判断した
    let mut old = r("aoba/contraindications");
    if let Event::Reference { root, .. } = &mut old {
        *root = "11".repeat(32);
    }
    let stale = Trace { events: vec![old, r("aoba/interactions"), d("prescribe:aoba")] };
    // 処方したあとに、資料を見た
    let order = Trace {
        events: vec![d("prescribe:aoba"), r("aoba/contraindications"), r("aoba/interactions")],
    };
    Traces { good, missing, forged, stale, order }
}
