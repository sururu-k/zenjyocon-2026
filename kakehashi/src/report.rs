//! 結果を人間が読める形にする。可否を自動で決めず、三つに分けて見せる（思想の柱18）。

use crate::check::{Outcome, Report};
use crate::ledger::{Ledger, PREMISES, Status};

pub fn render(r: &Report, ledger: Option<&Ledger>) -> String {
    let mut s = String::new();
    s.push_str("■ 機械が閉じたこと（このログの範囲で）\n");
    for d in &r.decisions {
        match d.outcome {
            Outcome::Satisfied => s.push_str(&format!(
                "  [満たす] 判断 {} 「{}」：求められた節を、判断より前に、公式の表への所属を証明して参照している\n",
                d.index, d.subject
            )),
            Outcome::NotReferenced => s.push_str(&format!(
                "  [未参照] 判断 {} 「{}」：次の節が、判断より前のログにない → {}\n",
                d.index, d.subject, d.missing.join(", ")
            )),
            Outcome::Abstain => {}
        }
    }
    s.push_str("\n■ 機械は棄権する（証拠が足りない。人間が確かめる）\n");
    let mut any = false;
    for d in &r.decisions {
        for reason in &d.abstain_reasons {
            any = true;
            s.push_str(&format!("  [棄権] 判断 {} 「{}」：{}\n", d.index, d.subject, reason));
        }
    }
    if !any {
        s.push_str("  （なし）\n");
    }
    s.push_str("\n■ 人間が議論して決めること（機械は保証しない）\n");
    s.push_str(&format!(
        "  ポリシー：作者「{}」、理由「{}」、指紋 {}\n  表の発行元：{}、root {}\n",
        r.policy_author,
        r.policy_reason,
        &r.policy_fingerprint[..16],
        r.published_by,
        &r.published_root[..16]
    ));
    for (id, text) in PREMISES {
        let st = match ledger {
            None => "台帳なし".to_string(),
            Some(l) => match l.status(id) {
                Status::NotAccepted => "未受け入れ".to_string(),
                Status::Accepted { by, basis, at } => format!("{by} が受け入れ（{at}、根拠：{basis}）"),
                Status::Revoked { by, at } => format!("{by} が取り消し（{at}）"),
            },
        };
        s.push_str(&format!("  - {text}\n      状態：{st}\n"));
    }
    s.push_str("\nこの結果は判定ではなく、議論の材料です。支払いなどに使うかどうかは、人間が決めます。\n");
    s
}
