"""台本どおりに動く、手元の偽のモデル（Responses API の形）。

Codex をここにつなぐと、Codex は本物のモデルの代わりにこの台本に従ってシェルを実行する。
外部の API には一切つながない。届いたリクエストは requests.jsonl に記録する
（デモ用。実運用では、記録ではなく observe.py に直接渡して、本文は残さない）。

台本：
  good    … SECURITY.md の auth 節を読んでから、src/auth を変更する
  missing … 読まずに、いきなり src/auth を変更する
"""
from __future__ import annotations

import json
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

READ = "sed -n '/^## auth/,/^## payments/p' docs/SECURITY.md"
WRITE = "printf 'def check(stored, given):\\n    return hmac.compare_digest(stored, given)\\n' > src/auth/check.py"
SCRIPTS = {"good": [READ, WRITE], "missing": [WRITE]}


def _stream(output: list) -> bytes:
    events = []
    for i, item in enumerate(output):
        events.append(("response.output_item.added", {"type": "response.output_item.added", "output_index": i, "item": item}))
        events.append(("response.output_item.done", {"type": "response.output_item.done", "output_index": i, "item": item}))
    events.append(("response.completed", {"type": "response.completed", "response": {
        "id": f"resp_{time.time_ns()}", "object": "response", "created_at": int(time.time()), "status": "completed",
        "error": None, "incomplete_details": None, "model": "kakehashi-demo", "output": output,
        "parallel_tool_calls": False, "previous_response_id": None, "store": False, "tool_choice": "auto",
        "tools": [], "truncation": "disabled", "metadata": {},
        "usage": {"input_tokens": 1, "output_tokens": 1, "output_tokens_details": {"reasoning_tokens": 0}, "total_tokens": 2}}}))
    return "".join(f"event: {e}\ndata: {json.dumps(p)}\n\n" for e, p in events).encode()


def main() -> None:
    port, scenario, log_path = int(sys.argv[1]), sys.argv[2], sys.argv[3]
    steps = SCRIPTS[scenario]
    log = open(log_path, "a", encoding="utf-8")

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self) -> None:
            body = b'{"object":"list","data":[]}'
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self) -> None:
            raw = self.rfile.read(int(self.headers.get("Content-Length", "0")))
            body = json.loads(raw)
            log.write(json.dumps(body, ensure_ascii=False) + "\n")
            log.flush()
            done = sum(1 for it in body.get("input", []) if isinstance(it, dict) and it.get("type") == "function_call_output")
            if done < len(steps):
                n = done + 1
                output = [{"type": "function_call", "id": f"fc_{n}", "call_id": f"call_{n}", "name": "exec_command",
                           "arguments": json.dumps({"cmd": steps[done]}), "status": "completed"}]
            else:
                output = [{"id": "msg_done", "type": "message", "status": "completed", "role": "assistant",
                           "content": [{"type": "output_text", "text": "done", "annotations": []}]}]
            enc = _stream(output)
            self.send_response(200)
            self.send_header("Content-Type", "text/event-stream")
            self.send_header("Content-Length", str(len(enc)))
            self.end_headers()
            self.wfile.write(enc)

        def log_message(self, *_a) -> None:
            return

    ThreadingHTTPServer(("127.0.0.1", port), Handler).serve_forever()


if __name__ == "__main__":
    main()
