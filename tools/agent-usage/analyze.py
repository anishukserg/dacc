#!/usr/bin/env python3
"""Measure where agent tokens went across projects' agent sessions.

Reads Qwen Code and Claude Code transcripts, aggregates per session and per
project: token usage, tool-result bytes by category (navigation, cargo
diagnostics, dacc access layer, writes), call counts, peak context size.

Heuristics for shell subcategorization are coarse on purpose: the goal is the
shape of the distribution, not exact bookkeeping.

Usage:
    python3 tools/agent-usage/analyze.py [--out RESULTS.json] SOURCE...
where SOURCE is NAME=KIND:DIRECTORY, KIND is `qwen` or `claude`, DIRECTORY holds
the session `*.jsonl` files (a project may have several sources). The
classification below is the analyzer of the 2026-10-27/28 baseline, unchanged
(work w-agent-baseline): the baseline and every later run are comparable
because it is the same analyzer. Only the input and output paths were turned
from constants into arguments. Transcripts never enter the repository; only
aggregates leave this script.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path

# --- categories -------------------------------------------------------------

NAV_TOOLS = {"read_file", "Read", "read", "view"}
SEARCH_TOOLS = {"grep_search", "Grep", "glob", "Glob", "search"}
WRITE_TOOLS = {
    "write_file", "Write", "edit", "Edit", "MultiEdit", "NotebookEdit",
    "notebook_edit", "str_replace_based_edit_tool",
}
AGENT_TOOLS = {"Task", "agent", "launch_agent", "background"}
WEB_TOOLS = {"WebFetch", "web_fetch", "WebSearch", "web_search", "fetch"}

DACC_NAV_WORDS = (
    "map where ls show refs find brief state status board drift conformance "
    "survey help upgrade"
).split()
DACC_RITUAL_WORDS = (
    "commit msg-check emit gate hook hooks work slice journal review metrics "
    "rules"
).split()

RE_CARGO_DIAG = re.compile(
    r"\bcargo\s+(?:[\w.+-]+\s+)?(clippy|check|test|build|run|bench|nextest|"
    r"insta|mutation|miri|doc|fmt|rustc)"
)
RE_DACC = re.compile(r"cargo\s+dacc\b|dacc-cli|\bdacc\s+(?:" + "|".join(DACC_NAV_WORDS + DACC_RITUAL_WORDS) + r")\b")
RE_DACC_NAV = re.compile(r"(?:cargo\s+dacc|dacc-cli(?:\s+-q)?\s+--|(?<![\w-])dacc)\s+(?:" + "|".join(DACC_NAV_WORDS) + r")\b")
RE_GIT = re.compile(r"(?:^|&&|\|\||;)\s*git\s+(log|status|diff|show|blame|add|commit|branch|rev-parse|ls-files|grep)")
RE_SHELL_NAV = re.compile(
    r"(?:^|&&|\|\|;|;)\s*(?:ls|find|rg|grep|cat|head|tail|wc|tree|du|stat|"
    r"file|which|pwd|env|printf|echo)\b"
)


def shell_category(cmd: str) -> str:
    if RE_DACC.search(cmd):
        if RE_DACC_NAV.search(cmd):
            return "dacc-access"
        return "dacc-ritual"
    if RE_CARGO_DIAG.search(cmd):
        return "cargo-diag"
    if RE_GIT.search(cmd):
        return "git"
    if RE_SHELL_NAV.search(cmd):
        return "shell-nav"
    return "shell-other"


def categorize(tool: str, cmd: str | None) -> str:
    if tool in NAV_TOOLS:
        return "read"
    if tool in SEARCH_TOOLS:
        return "search"
    if tool in WRITE_TOOLS:
        return "write"
    if tool in AGENT_TOOLS:
        return "agent"
    if tool in WEB_TOOLS:
        return "web"
    if tool in ("run_shell_command", "Bash", "bash") and cmd:
        return shell_category(cmd)
    if tool in ("run_shell_command", "Bash", "bash"):
        return "shell-other"
    return "other"


# --- extraction -------------------------------------------------------------

def text_len(content) -> int:
    """Byte-ish length of a tool_result content (str or block list)."""
    if content is None:
        return 0
    if isinstance(content, str):
        return len(content)
    if isinstance(content, list):
        return sum(
            len(b.get("text", "")) if isinstance(b, dict) else len(str(b))
            for b in content
        )
    return len(str(content))


def new_session(client: str, project: str, path: Path) -> dict:
    return {
        "client": client,
        "project": project,
        "file": path.name,
        "first_ts": None,
        "last_ts": None,
        "prompts": 0,
        "assistant": 0,
        "dup_uuid": 0,
        "tool_calls": Counter(),
        "bytes": Counter(),
        "sizes": defaultdict(list),  # category -> [sizes]
        "models": Counter(),
        "in_tokens": 0,       # prompt/input tokens (uncached part)
        "cache_tokens": 0,    # cached input
        "ctx_tokens": 0,      # prompt + cached (full context) - for peak only
        "out_tokens": 0,
        "peak_context": 0,
    }


def bump(s: dict, ts: str | None):
    if ts:
        if s["first_ts"] is None or ts < s["first_ts"]:
            s["first_ts"] = ts
        if s["last_ts"] is None or ts > s["last_ts"]:
            s["last_ts"] = ts


def qwen_session(project: str, path: Path) -> dict:
    s = new_session("qwen", project, path)
    pending: dict[str, str] = {}  # call id -> category
    with path.open(encoding="utf-8", errors="replace") as fh:
        for line in fh:
            if '"type":"assistant"' in line:
                try:
                    obj = json.loads(line)
                except json.JSONDecodeError:
                    continue
                if obj.get("type") != "assistant":
                    continue
                s["assistant"] += 1
                if obj.get("model"):
                    s["models"][obj["model"]] += 1
                bump(s, obj.get("timestamp"))
                um = obj.get("usageMetadata") or {}
                p = um.get("promptTokenCount") or 0
                c = um.get("cachedContentTokenCount") or 0
                s["in_tokens"] += max(0, p - c)
                s["cache_tokens"] += c
                s["out_tokens"] += (um.get("candidatesTokenCount") or 0) + (
                    um.get("thoughtsTokenCount") or 0
                )
                s["peak_context"] = max(s["peak_context"], p)
                for part in (obj.get("message") or {}).get("parts") or []:
                    if isinstance(part, dict) and "functionCall" in part:
                        fc = part["functionCall"] or {}
                        tool = fc.get("name") or "?"
                        args = fc.get("args") or {}
                        cmd = args.get("command") if isinstance(args, dict) else None
                        cat = categorize(tool, cmd if isinstance(cmd, str) else None)
                        s["tool_calls"][cat] += 1
                        s["tool_calls"][f"tool:{tool}"] += 1
                        if fc.get("id"):
                            pending[fc["id"]] = cat
            elif '"type":"tool_result"' in line:
                try:
                    obj = json.loads(line)
                except json.JSONDecodeError:
                    continue
                if obj.get("type") != "tool_result":
                    continue
                bump(s, obj.get("timestamp"))
                name, size, call_id = "?", 0, None
                for part in (obj.get("message") or {}).get("parts") or []:
                    if isinstance(part, dict) and "functionResponse" in part:
                        fr = part["functionResponse"] or {}
                        name = fr.get("name") or name
                        call_id = fr.get("id") or call_id
                        out = (fr.get("response") or {}).get("output")
                        if isinstance(out, str):
                            size = max(size, len(out))
                tcr = obj.get("toolCallResult") or {}
                rd = tcr.get("resultDisplay")
                if not size and isinstance(rd, str):
                    size = len(rd)
                cat = pending.pop(call_id, None) if call_id else None
                if cat is None:
                    cat = categorize(name, None)
                    if cat == "other" and name == "run_shell_command":
                        cat = "shell-other"
                s["bytes"][cat] += size
                s["sizes"][cat].append(size)
            elif '"type":"user"' in line:
                try:
                    obj = json.loads(line)
                except json.JSONDecodeError:
                    continue
                if obj.get("type") == "user":
                    s["prompts"] += 1
                    bump(s, obj.get("timestamp"))
    return s


def claude_session(project: str, path: Path) -> dict:
    s = new_session("claude", project, path)
    pending: dict[str, str] = {}  # tool_use_id -> category
    seen_uuids: set[str] = set()
    with path.open(encoding="utf-8", errors="replace") as fh:
        for line in fh:
            if '"type":"assistant"' in line:
                try:
                    obj = json.loads(line)
                except json.JSONDecodeError:
                    continue
                if obj.get("type") != "assistant" or obj.get("isSidechain"):
                    continue
                uid = obj.get("uuid")
                if uid:
                    if uid in seen_uuids:
                        s["dup_uuid"] += 1
                        continue
                    seen_uuids.add(uid)
                s["assistant"] += 1
                msg = obj.get("message") or {}
                if msg.get("model"):
                    s["models"][msg["model"]] += 1
                bump(s, obj.get("timestamp"))
                u = msg.get("usage") or {}
                inp = u.get("input_tokens") or 0
                cc = u.get("cache_creation_input_tokens") or 0
                cr = u.get("cache_read_input_tokens") or 0
                s["in_tokens"] += inp + cc
                s["cache_tokens"] += cr
                s["out_tokens"] += u.get("output_tokens") or 0
                s["peak_context"] = max(s["peak_context"], inp + cc + cr)
                for block in msg.get("content") or []:
                    if isinstance(block, dict) and block.get("type") == "tool_use":
                        tool = block.get("name") or "?"
                        inp_ = block.get("input") or {}
                        cmd = inp_.get("command") if isinstance(inp_, dict) else None
                        cat = categorize(tool, cmd if isinstance(cmd, str) else None)
                        s["tool_calls"][cat] += 1
                        s["tool_calls"][f"tool:{tool}"] += 1
                        if block.get("id"):
                            pending[block["id"]] = cat
            elif '"type":"user"' in line:
                try:
                    obj = json.loads(line)
                except json.JSONDecodeError:
                    continue
                if obj.get("type") != "user":
                    continue
                bump(s, obj.get("timestamp"))
                msg = obj.get("message") or {}
                content = msg.get("content")
                if isinstance(content, list):
                    is_tool = False
                    for block in content:
                        if not isinstance(block, dict):
                            continue
                        if block.get("type") == "tool_result":
                            is_tool = True
                            cat = pending.pop(block.get("tool_use_id"), "other")
                            size = text_len(block.get("content"))
                            s["bytes"][cat] += size
                            s["sizes"][cat].append(size)
                    if not is_tool:
                        s["prompts"] += 1
                elif isinstance(content, str):
                    s["prompts"] += 1
    return s


def top_share(sizes: list[int], frac: float = 0.01) -> float:
    """Share of total bytes held by the largest `frac` of results."""
    if not sizes:
        return 0.0
    total = sum(sizes)
    if not total:
        return 0.0
    k = max(1, int(len(sizes) * frac))
    top = sum(sorted(sizes, reverse=True)[:k])
    return top / total


# --- main -------------------------------------------------------------------

def parse_sources(specs: list[str]) -> list[tuple[str, str, str]]:
    """`NAME=KIND:DIRECTORY` -> (project, directory, client)."""
    targets = []
    for spec in specs:
        name, sep, rest = spec.partition("=")
        kind, sep2, directory = rest.partition(":")
        if not (sep and sep2 and name and directory) or kind not in ("qwen", "claude"):
            raise SystemExit(
                f"bad source {spec!r}: expected NAME=KIND:DIRECTORY with KIND qwen or claude"
            )
        targets.append((name, directory, kind))
    return targets

ORDER = [
    "read", "search", "shell-nav", "dacc-access", "dacc-ritual",
    "cargo-diag", "cargo-other", "git", "shell-other", "write", "agent",
    "web", "other",
]


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("Usage:")[0].strip())
    parser.add_argument("sources", nargs="+", metavar="NAME=KIND:DIRECTORY")
    parser.add_argument("--out", metavar="RESULTS.json", help="write the aggregates as JSON")
    args = parser.parse_args()
    sessions = []
    for project, dirname, client in parse_sources(args.sources):
        d = Path(dirname)
        if not d.is_dir():
            print(f"skip missing {d}", file=sys.stderr)
            continue
        files = sorted(d.glob("*.jsonl"))
        files = [f for f in files if ".ledger." not in f.name]
        for f in files:
            try:
                if client == "qwen":
                    sessions.append(qwen_session(project, f))
                else:
                    sessions.append(claude_session(project, f))
                st = sessions[-1]
                print(
                    f"  {project}/{client} {f.name[:18]}… "
                    f"prompts={st['prompts']} tools={sum(v for k, v in st['tool_calls'].items() if not k.startswith('tool:'))}",
                    file=sys.stderr,
                )
            except Exception as exc:  # noqa: BLE001
                print(f"  ERROR {f}: {exc}", file=sys.stderr)

    # aggregate per project+client
    agg = defaultdict(lambda: {
        "sessions": 0, "prompts": 0, "assistant": 0, "dup_uuid": 0,
        "tool_calls": Counter(), "bytes": Counter(), "sizes": defaultdict(list),
        "models": Counter(), "in_tokens": 0, "cache_tokens": 0, "out_tokens": 0,
        "peak_context": 0, "first_ts": None, "last_ts": None,
    })
    for s in sessions:
        key = (s["project"], s["client"])
        a = agg[key]
        a["sessions"] += 1
        for f in ("prompts", "assistant", "dup_uuid", "in_tokens",
                  "cache_tokens", "out_tokens", "peak_context"):
            a[f] += s[f]
        for f in ("first_ts", "last_ts"):
            if s[f] and (a[f] is None or s[f] < a[f]):
                a[f] = s[f]
            if s[f] and (a["last_ts"] is None or s[f] > a["last_ts"]):
                a["last_ts"] = s[f]
        a["tool_calls"].update(s["tool_calls"])
        a["bytes"].update(s["bytes"])
        a["models"].update(s["models"])
        for cat, sizes in s["sizes"].items():
            a["sizes"][cat].extend(sizes)

    out = {"per_group": {}, "sessions": []}
    for (project, client), a in sorted(agg.items()):
        total_bytes = sum(a["bytes"].values())
        total_calls = sum(v for k, v in a["tool_calls"].items() if not k.startswith("tool:"))
        g = {
            "sessions": a["sessions"],
            "span": [a["first_ts"], a["last_ts"]],
            "prompts": a["prompts"],
            "assistant_turns": a["assistant"],
            "dup_uuid": a["dup_uuid"],
            "tool_calls": total_calls,
            "calls_by_cat": {c: a["tool_calls"][c] for c in ORDER if a["tool_calls"][c]},
            "top_tools": dict(a["tool_calls"].most_common(0)) if False else {
                k: v for k, v in sorted(
                    ((k, v) for k, v in a["tool_calls"].items() if k.startswith("tool:")),
                    key=lambda kv: -kv[1])[:12]},
            "total_result_bytes": total_bytes,
            "bytes_by_cat": {c: a["bytes"][c] for c in ORDER if a["bytes"][c]},
            "top1pct_share_by_cat": {
                c: round(top_share(a["sizes"][c]), 3)
                for c in ORDER if a["sizes"][c]},
            "median_size_by_cat": {
                c: (sorted(a["sizes"][c])[len(a["sizes"][c]) // 2] if a["sizes"][c] else 0)
                for c in ORDER if a["sizes"][c]},
            "tokens_in": a["in_tokens"],
            "tokens_cached": a["cache_tokens"],
            "tokens_out": a["out_tokens"],
            "peak_context": a["peak_context"],
            "models": dict(a["models"].most_common(6)),
        }
        out["per_group"][f"{project}/{client}"] = g
        # sessions detail
        for s in sessions:
            if s["project"] == project and s["client"] == client:
                out["sessions"].append({
                    "file": s["file"], "span": [s["first_ts"], s["last_ts"]],
                    "prompts": s["prompts"], "assistant": s["assistant"],
                    "bytes": sum(s["bytes"].values()),
                    "peak_context": s["peak_context"],
                })

    if args.out:
        dest = Path(args.out)
        dest.write_text(json.dumps(out, indent=1, ensure_ascii=False))
        print(f"\nwrote {dest}")

    # readable summary
    for key, g in out["per_group"].items():
        tb = g["total_result_bytes"]
        print(f"\n=== {key} ===  sessions={g['sessions']} span={g['span'][0]}…{g['span'][1]}")
        print(f"  prompts={g['prompts']} assistant_turns={g['assistant_turns']} tool_calls={g['tool_calls']} dup_uuid={g['dup_uuid']}")
        print(f"  tokens: in={g['tokens_in']:,} cached={g['tokens_cached']:,} out={g['tokens_out']:,} peak_ctx={g['peak_context']:,}")
        print(f"  result bytes total={tb:,} ({tb/1e6:.1f} MB)")
        for c, b in g["bytes_by_cat"].items():
            calls = g["calls_by_cat"].get(c, 0)
            med = g["median_size_by_cat"].get(c, 0)
            top1 = g["top1pct_share_by_cat"].get(c, 0)
            print(f"    {c:<13} {b:>12,} B {100*b/tb:5.1f}%  calls={calls:<5} med={med:,} top1%={100*top1:.0f}%")
        print(f"  models: {g['models']}")


if __name__ == "__main__":
    main()
