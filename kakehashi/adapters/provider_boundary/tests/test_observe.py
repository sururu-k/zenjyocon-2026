import json, sys, unittest
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from observe import Observer

SECS = [{"id": "s/auth", "text": "比較は定数時間で行う。\n平文で保存しない。"},
        {"id": "s/pay", "text": "金額は整数で扱う。"}]
DEC = [{"pattern": r">\s*src/auth/", "subject": "edit:auth"}]

def call(cid, cmd):
    return {"type": "function_call", "call_id": cid, "name": "exec_command", "arguments": json.dumps({"cmd": cmd})}

def out(cid, text):
    return {"type": "function_call_output", "call_id": cid, "output": text}

class T(unittest.TestCase):
    def test_order_and_dedup(self):
        o = Observer(SECS, DEC)
        o.observe_request({"input": [call("1", "cat docs"), out("1", "## auth\n比較は定数時間で行う。 平文で保存しない。\n")]})
        o.observe_request({"input": [call("1", "cat docs"), out("1", "## auth\n比較は定数時間で行う。 平文で保存しない。\n"),
                                     call("2", "echo x > src/auth/a.py"), out("2", "")]})
        self.assertEqual(o.plain_log(), [{"ref": "s/auth"}, {"decide": "edit:auth"}])

    def test_partial_text_is_not_a_reference(self):
        o = Observer(SECS, DEC)
        o.observe_request({"input": [call("1", "head -1 docs"), out("1", "比較は定数時間で行う。")]})
        self.assertEqual(o.plain_log(), [])

    def test_structured_output(self):
        o = Observer(SECS, DEC)
        o.observe_request({"input": [out("9", [{"type": "input_text", "text": "金額は整数で扱う。"}])]})
        self.assertEqual(o.plain_log(), [{"ref": "s/pay"}])

if __name__ == "__main__":
    unittest.main()
