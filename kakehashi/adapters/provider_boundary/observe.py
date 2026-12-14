"""Provider boundary adapter.

AI クライアント（Codex など）と提供元の間で、リクエストの中身を観測し、
kakehashi の「普通のログ」（[{"ref": 節ID}, {"decide": 判断}]）を作る。

- 参照：ツールの出力（function_call_output）に、公開された節の本文がそのまま含まれていれば、
  その節を「読んだ」とみなす。部分しか含まれない場合は参照にしない（機械は推測しない）。
- 判断：ツールの呼び出し（function_call）のうち、設定した正規表現に合うものを判断とみなす。

本文はここから外に出さない。残すのは節の ID と判断の名前だけ。
所属の証明は、このログを `kakehashi record` に通して付ける。
"""
from __future__ import annotations

import json
import re
import sys
from dataclasses import dataclass, field


def _norm(text: str) -> str:
    return re.sub(r"\s+", " ", text).strip()


def _output_text(item: dict) -> str:
    out = item.get("output", "")
    if isinstance(out, str):
        return out
    if isinstance(out, list):  # structured content
        return "\n".join(p.get("text", "") for p in out if isinstance(p, dict))
    if isinstance(out, dict):
        return str(out.get("content", "") or out.get("output", ""))
    return str(out)


def _call_text(item: dict) -> str:
    args = item.get("arguments", "")
    try:
        parsed = json.loads(args) if isinstance(args, str) else args
    except json.JSONDecodeError:
        return str(args)
    if isinstance(parsed, dict):
        cmd = parsed.get("cmd", parsed.get("command", ""))
        return " ".join(cmd) if isinstance(cmd, list) else str(cmd)
    return str(parsed)


@dataclass
class Observer:
    sections: list[dict]  # [{"id","text"}]
    decisions: list[dict]  # [{"pattern": regex, "subject": "edit:auth"}]
    seen: set = field(default_factory=set)
    events: list = field(default_factory=list)

    def observe_request(self, body: dict) -> None:
        """1 回分のリクエスト（Responses API の形）を読む。履歴は毎回まるごと届くので、call_id で重複を除く。"""
        for item in body.get("input", []):
            if not isinstance(item, dict):
                continue
            kind = item.get("type")
            key = (kind, item.get("call_id"))
            if kind not in ("function_call", "function_call_output") or key in self.seen:
                continue
            self.seen.add(key)
            if kind == "function_call_output":
                text = _norm(_output_text(item))
                for sec in self.sections:
                    if _norm(sec["text"]) and _norm(sec["text"]) in text:
                        self.events.append({"ref": sec["id"]})
            else:
                cmd = _call_text(item)
                for rule in self.decisions:
                    if re.search(rule["pattern"], cmd):
                        self.events.append({"decide": rule["subject"]})
                        break

    def plain_log(self) -> list:
        return self.events


def main(argv: list[str]) -> int:
    if len(argv) != 5:
        print("使い方：observe.py <sections.json> <decisions.json> <requests.jsonl> <plain_log.json>", file=sys.stderr)
        return 2
    sections = json.load(open(argv[1], encoding="utf-8"))
    decisions = json.load(open(argv[2], encoding="utf-8"))
    obs = Observer(sections, decisions)
    for line in open(argv[3], encoding="utf-8"):
        line = line.strip()
        if line:
            obs.observe_request(json.loads(line))
    json.dump(obs.plain_log(), open(argv[4], "w", encoding="utf-8"), ensure_ascii=False)
    print(f"{len(obs.events)} 件の出来事を記録した（本文は残していない）")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
