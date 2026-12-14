//! 仕様との突き合わせ。検証器（check）が、独立に書いた単純な仕様と、ランダムなログ 20000 本で一致するかを確かめる。
//! これは証明ではなくテストである。Lean の定理（lean/Kakehashi.lean）が機械で検査できるようになるまでの代わり。

use kakehashi::check::{Outcome, check};
use kakehashi::demo;
use kakehashi::model::{Event, Trace};

/// 外部の乱数クレートを使わない、固定シードの擬似乱数。
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Good,
    Forged,
    Stale,
}

#[test]
fn checker_agrees_with_the_plain_spec_on_random_traces() {
    let sections = demo::sections();
    let tree = demo::tree(&sections);
    let published = demo::published(&sections);
    let policy = demo::policy();
    let drugs = ["aoba", "kiri", "sora"];
    let mut rng = Rng(0x9E3779B97F4A7C15);

    for case in 0..20_000 {
        let mut events = Vec::new();
        // 仕様側の記録：(節ID, 種類) の並びと、判断（薬名）
        let mut spec_refs: Vec<(String, Kind)> = Vec::new();
        let mut spec_decisions: Vec<(usize, &str)> = Vec::new(); // (参照の数, 薬)

        for _ in 0..rng.below(9) {
            if rng.below(3) == 0 {
                let d = drugs[rng.below(3)];
                spec_decisions.push((spec_refs.len(), d));
                events.push(Event::Decision { subject: format!("prescribe:{d}") });
            } else {
                let d = drugs[rng.below(3)];
                let part = ["contraindications", "interactions", "dosage"][rng.below(3)];
                let id = format!("{d}/{part}");
                let kind = [Kind::Good, Kind::Good, Kind::Forged, Kind::Stale][rng.below(4)];
                let mut ev = demo::reference(&sections, &tree, &published.root, &id);
                if let Event::Reference { text, root, .. } = &mut ev {
                    match kind {
                        Kind::Forged => *text = format!("{text}（改ざん）"),
                        Kind::Stale => *root = "22".repeat(32),
                        Kind::Good => {}
                    }
                }
                spec_refs.push((id, kind));
                events.push(ev);
            }
        }

        let report = check(&published, &policy, &Trace { events });
        assert_eq!(report.decisions.len(), spec_decisions.len(), "case {case}");

        for (dv, (n_before, drug)) in report.decisions.iter().zip(&spec_decisions) {
            let before = &spec_refs[..*n_before];
            let required = [format!("{drug}/contraindications"), format!("{drug}/interactions")];
            // 仕様：各 required について、前に Good の参照があるか／Good はないが Forged・Stale があるか／何もないか
            let mut missing = 0;
            let mut unknown = 0;
            for need in &required {
                if before.iter().any(|(id, k)| id == need && *k == Kind::Good) {
                    continue;
                }
                if before.iter().any(|(id, _)| id == need) {
                    unknown += 1;
                } else {
                    missing += 1;
                }
            }
            let expected = if missing > 0 {
                Outcome::NotReferenced
            } else if unknown > 0 {
                Outcome::Abstain
            } else {
                Outcome::Satisfied
            };
            assert_eq!(dv.outcome, expected, "case {case}: {:?}", dv);
            // 定理の本体：Satisfied なら、求められた各節について、判断より前に本物の参照がある
            if dv.outcome == Outcome::Satisfied {
                for need in &required {
                    assert!(before.iter().any(|(id, k)| id == need && *k == Kind::Good), "case {case}");
                }
            }
        }
    }
}
