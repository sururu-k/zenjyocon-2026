//! 前提の差分。ポリシーが変わったとき、何が増えて何が消えたかだけを示す。
//! 変わった所は、人間が議論し直す所。

use crate::model::Policy;

pub fn diff(old: &Policy, new: &Policy) -> Vec<String> {
    let mut out = Vec::new();
    if old.author != new.author {
        out.push(format!("作者が変わった：「{}」→「{}」", old.author, new.author));
    }
    if old.reason != new.reason {
        out.push(format!("理由が変わった：「{}」→「{}」", old.reason, new.reason));
    }
    let key = |p: &Policy| -> Vec<(String, Vec<String>)> {
        let mut v: Vec<_> = p.rules.iter().map(|r| (r.subject_prefix.clone(), r.required.clone())).collect();
        v.sort();
        v
    };
    let (o, n) = (key(old), key(new));
    for (prefix, req) in &o {
        match n.iter().find(|(p, _)| p == prefix) {
            None => out.push(format!("規則が消えた：「{prefix}」（求めていた節：{}）", req.join(", "))),
            Some((_, nreq)) => {
                for r in req.iter().filter(|r| !nreq.contains(r)) {
                    out.push(format!("「{prefix}」で求める節が減った：{r}（以前は見なければならなかった）"));
                }
                for r in nreq.iter().filter(|r| !req.contains(r)) {
                    out.push(format!("「{prefix}」で求める節が増えた：{r}"));
                }
            }
        }
    }
    for (prefix, req) in &n {
        if !o.iter().any(|(p, _)| p == prefix) {
            out.push(format!("規則が増えた：「{prefix}」（求める節：{}）", req.join(", ")));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo;

    #[test]
    fn same_policy_has_no_diff() {
        assert!(diff(&demo::policy(), &demo::policy()).is_empty());
    }

    #[test]
    fn dropping_a_required_section_is_reported_as_weakening() {
        let mut new = demo::policy();
        new.rules[0].required.pop();
        let d = diff(&demo::policy(), &new);
        assert_eq!(d.len(), 1);
        assert!(d[0].contains("減った"));
    }

    #[test]
    fn added_rule_and_changed_author_are_reported() {
        let mut new = demo::policy();
        new.author = "別の人".into();
        new.rules.push(crate::model::Rule { subject_prefix: "discharge:".into(), required: vec!["{arg}/dosage".into()] });
        let d = diff(&demo::policy(), &new);
        assert!(d.iter().any(|s| s.contains("作者が変わった")));
        assert!(d.iter().any(|s| s.contains("規則が増えた")));
    }
}
