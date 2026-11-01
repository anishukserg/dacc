"""Tests of the agent usage analyzer on small synthetic transcripts."""
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("analyze.py")
TS = "2026-10-28T10:00:00.000Z"


def line(obj) -> str:
    # The analyzer pre-filters lines by the text `"type":"assistant"`, so the
    # transcript is written compactly, as the clients write it.
    return json.dumps(obj, separators=(",", ":"), ensure_ascii=False)


def write(path: Path, objs) -> None:
    path.write_text("\n".join(line(o) for o in objs) + "\n", encoding="utf-8")


def claude_tool(call_id: str, name: str, **inp):
    return {"type": "tool_use", "id": call_id, "name": name, "input": inp}


def claude_result(call_id: str, size: int):
    return {"type": "tool_result", "tool_use_id": call_id, "content": "x" * size}


def run(*sources: str, out: Path | None = None) -> subprocess.CompletedProcess:
    cmd = [sys.executable, str(SCRIPT)]
    if out:
        cmd += ["--out", str(out)]
    return subprocess.run(cmd + list(sources), capture_output=True, text=True)


class ClaudeTranscript(unittest.TestCase):
    def setUp(self):
        self.dir = Path(tempfile.mkdtemp())
        usage = {
            "input_tokens": 10,
            "cache_creation_input_tokens": 5,
            "cache_read_input_tokens": 100,
            "output_tokens": 7,
        }
        calls = [
            claude_tool("t1", "Read", file_path="a.rs"),
            claude_tool("t2", "Bash", command="cargo dacc map"),
            claude_tool("t3", "Bash", command="cargo test -p x"),
            claude_tool("t4", "Bash", command="git status"),
            claude_tool("t5", "Bash", command="ls -la"),
            claude_tool("t6", "Bash", command="make all"),
            claude_tool("t7", "Write", file_path="b.rs"),
        ]
        assistant = {
            "type": "assistant",
            "uuid": "u1",
            "timestamp": TS,
            "message": {"model": "claude-x", "usage": usage, "content": calls},
        }
        sidechain = dict(assistant, uuid="u2", isSidechain=True)
        write(
            self.dir / "s1.jsonl",
            [
                {"type": "user", "timestamp": TS, "message": {"content": "hello"}},
                assistant,
                assistant,  # the same uuid again: counted as a duplicate, once
                sidechain,  # a subagent's turn: not this session's
                {
                    "type": "user",
                    "timestamp": TS,
                    "message": {
                        "content": [
                            claude_result("t1", 100),
                            claude_result("t2", 20),
                            claude_result("t3", 30),
                            claude_result("t4", 40),
                            claude_result("t5", 50),
                            claude_result("t6", 60),
                            claude_result("t7", 70),
                        ]
                    },
                },
            ],
        )
        self.out = self.dir / "out.json"
        proc = run(f"proj=claude:{self.dir}", out=self.out)
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.group = json.loads(self.out.read_text())["per_group"]["proj/claude"]

    def test_calls_and_bytes_land_in_their_categories(self):
        expected = {
            "read": 100,
            "dacc-access": 20,
            "cargo-diag": 30,
            "git": 40,
            "shell-nav": 50,
            "shell-other": 60,
            "write": 70,
        }
        self.assertEqual(self.group["bytes_by_cat"], expected)
        self.assertEqual(self.group["calls_by_cat"], {k: 1 for k in expected})
        self.assertEqual(self.group["total_result_bytes"], 370)

    def test_tokens_prompts_and_duplicates(self):
        self.assertEqual(self.group["prompts"], 1)
        self.assertEqual(self.group["assistant_turns"], 1)
        self.assertEqual(self.group["dup_uuid"], 1)
        self.assertEqual(self.group["tokens_in"], 15)  # input + cache creation
        self.assertEqual(self.group["tokens_cached"], 100)
        self.assertEqual(self.group["tokens_out"], 7)
        self.assertEqual(self.group["peak_context"], 115)


class QwenTranscript(unittest.TestCase):
    def test_parts_tokens_and_ledger_files(self):
        d = Path(tempfile.mkdtemp())
        call = lambda cid, name, **args: {  # noqa: E731
            "functionCall": {"id": cid, "name": name, "args": args}
        }
        result = lambda cid, name, size: {  # noqa: E731
            "functionResponse": {
                "id": cid,
                "name": name,
                "response": {"output": "y" * size},
            }
        }
        write(
            d / "s1.jsonl",
            [
                {"type": "user", "timestamp": TS},
                {
                    "type": "assistant",
                    "timestamp": TS,
                    "model": "qwen-x",
                    "usageMetadata": {
                        "promptTokenCount": 100,
                        "cachedContentTokenCount": 60,
                        "candidatesTokenCount": 5,
                        "thoughtsTokenCount": 2,
                    },
                    "message": {
                        "parts": [
                            call("c1", "read_file"),
                            call("c2", "run_shell_command", command="rg foo"),
                            call("c3", "run_shell_command", command="cargo clippy"),
                        ]
                    },
                },
                {"type": "tool_result", "timestamp": TS, "message": {"parts": [result("c1", "read_file", 11)]}},
                {"type": "tool_result", "timestamp": TS, "message": {"parts": [result("c2", "run_shell_command", 22)]}},
                {"type": "tool_result", "timestamp": TS, "message": {"parts": [result("c3", "run_shell_command", 33)]}},
            ],
        )
        # A ledger file is not a transcript and must be ignored.
        write(d / "s1.ledger.jsonl", [{"type": "user", "timestamp": TS}])
        out = d / "out.json"
        proc = run(f"proj=qwen:{d}", out=out)
        self.assertEqual(proc.returncode, 0, proc.stderr)
        group = json.loads(out.read_text())["per_group"]["proj/qwen"]
        self.assertEqual(group["sessions"], 1)
        self.assertEqual(group["prompts"], 1)
        self.assertEqual(group["bytes_by_cat"], {"read": 11, "shell-nav": 22, "cargo-diag": 33})
        self.assertEqual(group["tokens_in"], 40)  # prompt minus cached
        self.assertEqual(group["tokens_cached"], 60)
        self.assertEqual(group["tokens_out"], 7)  # candidates + thoughts
        self.assertEqual(group["peak_context"], 100)


class Arguments(unittest.TestCase):
    def test_a_malformed_source_is_refused(self):
        for bad in ("nokind", "p=nokind", "p=gemini:/tmp", "=qwen:/tmp", "p=qwen:"):
            proc = run(bad)
            self.assertNotEqual(proc.returncode, 0, bad)
            self.assertIn("bad source", proc.stderr, bad)

    def test_a_missing_directory_is_skipped_not_fatal(self):
        proc = run("p=qwen:/nonexistent-agent-usage-dir")
        self.assertEqual(proc.returncode, 0, proc.stderr)
        self.assertIn("skip missing", proc.stderr)


if __name__ == "__main__":
    unittest.main()
