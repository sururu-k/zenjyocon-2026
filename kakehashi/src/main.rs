use std::fs;
use std::path::Path;

use kakehashi::check::check;
use kakehashi::ledger::{Kind, Ledger, PREMISES};
use kakehashi::model::*;
use kakehashi::{demo, report};

fn read<T: serde::de::DeserializeOwned>(p: &str) -> T {
    let s = fs::read_to_string(p).unwrap_or_else(|e| die(&format!("{p} を読めません：{e}")));
    serde_json::from_str(&s).unwrap_or_else(|e| die(&format!("{p} の形が違います：{e}")))
}

fn write<T: serde::Serialize>(p: &Path, v: &T) {
    fs::write(p, serde_json::to_string_pretty(v).unwrap() + "\n").unwrap();
}

fn die(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2)
}

const USAGE: &str = "kakehashi — 見るべき資料を、見たのか

使い方：
  kakehashi demo <出力先ディレクトリ>
      例の一式（架空の薬の資料、ポリシー、ログ5種、台帳）を作る
  kakehashi publish <sections.json> <published.json> [--publisher 名前] [--version 版]
      節の一覧から表を作り、発行元が公開する root を出す
  kakehashi verify <published.json> <policy.json> <trace.json> [--ledger ledger.json] [--json]
      ログを検証し、機械が閉じたこと／棄権／人間が決めることに分けて出す
  kakehashi record <sections.json> <plain_log.json> <trace.json>
      普通のログ（[{ref: 節ID}, {decide: 判断}] の形）に所属の証明を付けて、検証できるログにする
  kakehashi policy-diff <old_policy.json> <new_policy.json>
      ポリシーが変わったとき、何が増え、何が消えたかを出す（人間が議論し直す所）
  kakehashi ledger-add <ledger.json> accept <前提ID> <誰が> <根拠>
  kakehashi ledger-add <ledger.json> revoke <前提ID> <誰が> <根拠>
  kakehashi ledger-add <ledger.json> checker <名前> <版> <既知の問題>
  kakehashi ledger-verify <ledger.json>
  kakehashi premises
      人間が受け入れるかを選ぶ前提の一覧";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let a = |i: usize| args.get(i).map(String::as_str).unwrap_or_else(|| die(USAGE));
    match a(0) {
        "demo" => {
            let dir = Path::new(a(1));
            fs::create_dir_all(dir).unwrap();
            let sections = demo::sections();
            write(&dir.join("sections.json"), &sections);
            write(&dir.join("published.json"), &demo::published(&sections));
            write(&dir.join("policy.json"), &demo::policy());
            let t = demo::traces(&sections);
            write(&dir.join("trace_good.json"), &t.good);
            write(&dir.join("trace_missing.json"), &t.missing);
            write(&dir.join("trace_forged.json"), &t.forged);
            write(&dir.join("trace_stale.json"), &t.stale);
            write(&dir.join("trace_order.json"), &t.order);
            let mut l = Ledger::default();
            let policy = demo::policy();
            l.append(
                "2026-12-14",
                Kind::Policy {
                    fingerprint: kakehashi::check::policy_fingerprint(&policy),
                    author: policy.author.clone(),
                    reason: policy.reason.clone(),
                },
            );
            l.append(
                "2026-12-14",
                Kind::Checker {
                    name: "kakehashi".into(),
                    version: env!("CARGO_PKG_VERSION").into(),
                    known_issues: "SHA-256 と Merkle 木の自前実装。外部の監査は受けていない".into(),
                },
            );
            l.append(
                "2026-12-14",
                Kind::Accept {
                    premise_id: "rule-is-right".into(),
                    by: "架空病院 薬事委員会".into(),
                    basis: "委員会の議事録（架空）".into(),
                },
            );
            write(&dir.join("ledger.json"), &l);
            println!("{} に出力しました", dir.display());
        }
        "publish" => {
            let sections: Vec<Section> = read(a(1));
            let mut p = demo::published(&sections);
            if let Some(i) = args.iter().position(|x| x == "--publisher") {
                p.publisher = args.get(i + 1).cloned().unwrap_or_default();
            }
            if let Some(i) = args.iter().position(|x| x == "--version") {
                p.version = args.get(i + 1).cloned().unwrap_or_default();
            }
            write(Path::new(a(2)), &p);
            println!("root {}", p.root);
        }
        "verify" => {
            let published: Published = read(a(1));
            let policy: Policy = read(a(2));
            let trace: Trace = read(a(3));
            let ledger: Option<Ledger> = args
                .iter()
                .position(|x| x == "--ledger")
                .map(|i| read(args.get(i + 1).map(String::as_str).unwrap_or_else(|| die(USAGE))));
            if let Some(l) = &ledger {
                if let Err(seq) = l.verify_chain() {
                    die(&format!("台帳の鎖が壊れています（seq {seq}）。書き換えられた可能性があります"));
                }
            }
            let r = check(&published, &policy, &trace);
            if args.iter().any(|x| x == "--json") {
                println!("{}", serde_json::to_string_pretty(&r).unwrap());
            } else {
                print!("{}", report::render(&r, ledger.as_ref()));
            }
        }
        "ledger-add" => {
            let path = a(1);
            let mut l: Ledger = if Path::new(path).exists() { read(path) } else { Ledger::default() };
            let at = "（時刻は呼び出し側が与える）";
            let kind = match a(2) {
                "accept" => Kind::Accept { premise_id: a(3).into(), by: a(4).into(), basis: a(5).into() },
                "revoke" => Kind::Revoke { premise_id: a(3).into(), by: a(4).into(), basis: a(5).into() },
                "checker" => Kind::Checker { name: a(3).into(), version: a(4).into(), known_issues: a(5).into() },
                _ => die(USAGE),
            };
            let now = std::env::var("KAKEHASHI_AT").unwrap_or_else(|_| at.to_string());
            l.append(&now, kind);
            write(Path::new(path), &l);
            println!("head {}", l.head());
        }
        "ledger-verify" => {
            let l: Ledger = read(a(1));
            match l.verify_chain() {
                Ok(()) => println!("鎖は壊れていません。{} 件、head {}", l.entries.len(), l.head()),
                Err(seq) => die(&format!("seq {seq} で鎖が壊れています")),
            }
        }
        "record" => {
            let sections: Vec<Section> = read(a(1));
            let plain: Vec<kakehashi::record::Plain> = read(a(2));
            let tree = demo::tree(&sections);
            let root = hex::encode(tree.root());
            match kakehashi::record::record(&sections, &tree, &root, &plain) {
                Ok(t) => write(Path::new(a(3)), &t),
                Err(e) => die(&e),
            }
            println!("{} 件を記録しました", plain.len());
        }
        "policy-diff" => {
            let (o, n): (Policy, Policy) = (read(a(1)), read(a(2)));
            let d = kakehashi::diff::diff(&o, &n);
            if d.is_empty() {
                println!("差分なし");
            } else {
                for line in d {
                    println!("- {line}");
                }
                println!("\n変わった所は、人間が議論し直します。前提の受け入れも、取り直してください。");
            }
        }
        "premises" => {
            for (id, text) in PREMISES {
                println!("{id}\t{text}");
            }
        }
        _ => die(USAGE),
    }
}
