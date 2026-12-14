//! 記録の境界。
//! エージェントの普通のログ（何を参照し、何を判断したか）に、公式の表への所属の証明を付けて、
//! 検証できる形のログにする。この変換を誰が運用するかは、数学では閉じない（前提 log-is-complete）。

use serde::{Deserialize, Serialize};

use crate::merkle::Tree;
use crate::model::{Event, Section, Trace};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(untagged)]
pub enum Plain {
    Ref { r#ref: String },
    Decide { decide: String },
}

pub fn record(sections: &[Section], tree: &Tree, root_hex: &str, log: &[Plain]) -> Result<Trace, String> {
    let mut events = Vec::new();
    for item in log {
        match item {
            Plain::Ref { r#ref: id } => {
                let i = sections
                    .iter()
                    .position(|s| &s.id == id)
                    .ok_or_else(|| format!("表に節 {id} がありません"))?;
                events.push(Event::Reference {
                    section_id: id.clone(),
                    text: sections[i].text.clone(),
                    proof: tree.prove(i),
                    root: root_hex.to_string(),
                });
            }
            Plain::Decide { decide } => events.push(Event::Decision { subject: decide.clone() }),
        }
    }
    Ok(Trace { events })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check::{Outcome, check};
    use crate::demo;

    fn run(log: &str) -> Vec<Outcome> {
        let sections = demo::sections();
        let tree = demo::tree(&sections);
        let published = demo::published(&sections);
        let plain: Vec<Plain> = serde_json::from_str(log).unwrap();
        let trace = record(&sections, &tree, &published.root, &plain).unwrap();
        check(&published, &demo::policy(), &trace).decisions.into_iter().map(|d| d.outcome).collect()
    }

    #[test]
    fn plain_log_round_trips_to_satisfied() {
        let out = run(r#"[{"ref":"sora/contraindications"},{"ref":"sora/interactions"},{"decide":"prescribe:sora"}]"#);
        assert_eq!(out, vec![Outcome::Satisfied]);
    }

    #[test]
    fn plain_log_without_reference_is_not_referenced() {
        let out = run(r#"[{"decide":"prescribe:sora"}]"#);
        assert_eq!(out, vec![Outcome::NotReferenced]);
    }

    #[test]
    fn unknown_section_is_an_error() {
        let sections = demo::sections();
        let tree = demo::tree(&sections);
        let plain: Vec<Plain> = serde_json::from_str(r#"[{"ref":"ghost/x"}]"#).unwrap();
        assert!(record(&sections, &tree, "00", &plain).is_err());
    }
}
