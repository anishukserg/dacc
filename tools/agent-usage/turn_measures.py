#!/usr/bin/env python3
"""Measures by turn over Claude Code session transcripts.

Where analyze.py counts tool-result bytes by category, this script counts what
the next model request pays: the cache read of a turn is attributed to the
tools of the step before it, because that request carries their results.

Usage:
    python3 tools/agent-usage/turn_measures.py SECTION --project DIR --since DATE
        [--until DATE] [--allow SETTINGS.json ...] [--hint NAME=REGEX ...] ...

SECTION is one of turns, targets, weeks, expiry, cargo, runner, batch (see README.md).
DIR holds the session `*.jsonl` files, subagent transcripts included (for
Claude Code: ~/.claude/projects/<project>). DATE is an ISO date or date-time;
`--since` is inclusive, `--until` exclusive. Only the standard library is used.

Two facts about the records that every section depends on:
  * records of type `api-request-blob` are skipped;
  * one assistant message spans several records with one `message.id`; it is
    one turn, and its tool calls are the union over its records.

The output is numbers and classes. Command text, file names and search patterns
from the transcripts are never printed.
"""
from __future__ import annotations

import argparse
import collections
import datetime as dt
import functools
import glob
import json
import os
import re
import shlex
import sys

# --- shell command lines -----------------------------------------------------

Scan = collections.namedtuple("Scan", "parts heredoc subst bare")


@functools.lru_cache(maxsize=8192)
def scan(cmd: str) -> Scan:
    """Split a command line into its simple commands, honouring quotes.

    parts: [(separator, text)], the separator that precedes the part ('' for the
      first; one of && || ; | newline). An operator inside quotes or inside
      `$( )` does not split. Backslash escapes and `#` comments are honoured.
    heredoc: a `<<` outside quotes; the scan stops there, the rest is the body.
    subst: a `$(` or a backtick outside single quotes.
    bare: the command line with the contents of quotes dropped, for regexes that
      must not match inside a quoted string.
    """
    parts, text, bare, stack = [], [], [], []
    sep = ""
    heredoc = subst = False
    i, n = 0, len(cmd)

    def flush(next_sep):
        nonlocal sep
        t = "".join(text).strip()
        text.clear()
        if t:
            parts.append((sep, t))
            sep = next_sep
        else:
            sep = sep or next_sep

    while i < n:
        ch = cmd[i]
        top = stack[-1] if stack else ""
        in_quote = top in ("'", '"')
        if ch == "\\" and top != "'" and i + 1 < n:
            text.append(cmd[i : i + 2])
            if not in_quote:
                bare.append(cmd[i : i + 2])
            i += 2
            continue
        if top == "'":
            if ch == "'":
                stack.pop()
                bare.append(ch)
            text.append(ch)
            i += 1
            continue
        if top == '"':
            if ch == '"':
                stack.pop()
                bare.append(ch)
            elif cmd.startswith("$(", i):
                subst = True
                stack.append("(")
                text.append("$(")
                bare.append("$(")
                i += 2
                continue
            elif ch == "`":
                subst = True
            text.append(ch)
            i += 1
            continue
        # live context: top level, or inside `$( )`
        if cmd.startswith("<<", i):
            heredoc = True
            break
        if cmd.startswith("$(", i):
            subst = True
            stack.append("(")
            text.append("$(")
            bare.append("$(")
            i += 2
            continue
        if ch == "#" and not stack and (i == 0 or cmd[i - 1] in " \t\n;|&"):
            j = cmd.find("\n", i)
            j = n if j < 0 else j
            text.append(cmd[i:j])
            i = j
            continue
        if not stack and cmd[i : i + 2] in ("&&", "||"):
            flush(cmd[i : i + 2])
            bare.append(cmd[i : i + 2])
            i += 2
            continue
        if not stack and ch in ";|\n":
            flush(ch)
            bare.append(ch)
            i += 1
            continue
        if ch in "'\"":
            stack.append(ch)
        elif ch == "`":
            subst = True
        elif ch == ")" and top == "(":
            stack.pop()
        text.append(ch)
        bare.append(ch)
        i += 1
    flush("")
    return Scan(tuple(parts), heredoc, subst, "".join(bare))


def first_command(cmd: str) -> str:
    """The first command that is not a cd, an export or a comment."""
    for _, t in scan(cmd).parts:
        if t == "cd" or t.startswith(("cd ", "#", "export ")):
            continue
        return t
    return ""


def operations(cmd: str) -> int:
    """Commands in a line: pipe stages are one operation, && || ; newline add one."""
    parts = scan(cmd).parts
    return 1 + sum(1 for sep, _ in parts[1:] if sep != "|")


LOOP = re.compile(r"(for|while|until|if)\b")
ENV_ASSIGN = re.compile(r"^(\w+=\S*\s+)+")


def shape_of(cmd: str):
    """(shape, parts): heredoc | substitution | loop | single | chain.

    A pipeline counts as a chain. For the first three shapes no permission rule
    can match by prefix, so parts is empty.
    """
    s = scan(cmd)
    if s.heredoc:
        return "heredoc", []
    if s.subst:
        return "substitution", []
    texts = [t for _, t in s.parts]
    if texts and LOOP.match(texts[0]):
        return "loop", []
    return ("chain" if len(texts) > 1 else "single"), texts


TOOL_CLASSES = {
    "cargo": "cargo", "nextest": "cargo",
    "git": "git",
    "python": "python", "python3": "python",
    "rg": "search", "grep": "search", "egrep": "search", "fgrep": "search", "ag": "search",
    "cat": "read or filter", "head": "read or filter", "tail": "read or filter",
    "sed": "read or filter", "awk": "read or filter", "wc": "read or filter",
    "cut": "read or filter", "sort": "read or filter", "uniq": "read or filter",
    "tr": "read or filter", "nl": "read or filter", "xargs": "read or filter",
    "ls": "list", "find": "list", "tree": "list", "du": "list", "stat": "list", "file": "list",
    "cd": "cd",
    "echo": "echo", "printf": "echo",
}


def tool_class(part: str) -> str:
    """A fixed-vocabulary class of a command's program; never the text itself."""
    words = ENV_ASSIGN.sub("", part.strip()).split()
    return TOOL_CLASSES.get(os.path.basename(words[0]) if words else "", "other")


# --- permission rules --------------------------------------------------------


class Allow:
    """Prefix estimate of Claude Code's `permissions.allow` Bash rules.

    `Bash(x:*)` and `Bash(x *)` are prefixes, a rule with a star elsewhere is the
    text before the star, any other rule is an exact command. It is an estimate
    of the permission matcher, not the matcher itself.
    """

    def __init__(self, paths):
        self.prefix, self.exact = [], set()
        for path in paths:
            with open(path, encoding="utf-8") as f:
                data = json.load(f)
            allow = (data.get("permissions") or {}).get("allow") or []
            for rule in allow:
                if not (isinstance(rule, str) and rule.startswith("Bash(") and rule.endswith(")")):
                    continue
                rule = rule[5:-1]
                if rule.endswith(":*") or rule.endswith(" *"):
                    self.prefix.append(rule[:-2])
                elif "*" in rule:
                    self.prefix.append(rule.split("*")[0].rstrip())
                else:
                    self.exact.add(rule)

    def covers(self, part: str) -> bool:
        p = ENV_ASSIGN.sub("", part.strip())
        if p in self.exact:
            return True
        return any(
            not x or p == x or p.startswith(x + " ") or (x.endswith("/") and p.startswith(x))
            for x in self.prefix
        )

    def uncovered(self, parts):
        return [p for p in parts if not self.covers(p)]


# --- classification of tool calls --------------------------------------------

IDENT = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*(::[A-Za-z_][A-Za-z0-9_]*)*$")
DEF = re.compile(
    r"^(pub(\(\w+\))?\s+)?(async\s+)?(fn|struct|enum|trait|impl|type|const|static|mod|macro_rules!?)\b"
)
SEARCH_KIND = {
    "def": "search: definition",
    "ident": "search: one identifier",
    "idents": "search: several identifiers",
    "text": "search: text or regex",
}
EMPTY_RESULT = re.compile(r"^\s*(\(Bash completed with no output\)|No matches found|No files found)?\s*$")
DOC_EXT = (".md", ".mdc", ".xml", ".yaml", ".yml", ".toml", ".txt", ".json", ".tsv")

NAV = {
    "read .rs", "read docs", "read other",
    "search: definition", "search: one identifier", "search: several identifiers",
    "search: text or regex", "search docs", "shell search (unparsed)",
    "list files", "git read",
}

HINT_NAMES = ("ritual", "git-read", "build", "script", "docs", "logs")


class Patterns:
    """Built-in patterns, plus the project's own names given as `--hint NAME=REGEX`.

    ritual: commands that change git state or record work; git-read: read-only
    git wrappers; build: build/test wrappers; script: scripts; docs: documents
    and registers; logs: saved command output.
    """

    def __init__(self, hints=()):
        extra = {k: [] for k in HINT_NAMES}
        for h in hints:
            name, sep, rx = h.partition("=")
            if not sep or name not in extra or not rx:
                raise ValueError(f"--hint wants NAME=REGEX with NAME one of {', '.join(HINT_NAMES)}: {name!r}")
            re.compile(rx)
            extra[name].append(rx)

        def build(base, name):
            return re.compile("|".join([base] + extra[name]))

        self.git_read = re.compile(
            r"^git\s+(-C\s+\S+\s+)?(show|diff|log|blame|status|branch|rev-parse|merge-base|ls-files|worktree list|cat-file)\b"
        )
        self.git_read_hint = re.compile("|".join(extra["git-read"])) if extra["git-read"] else None
        self.ritual = build(r"git\s+(add|commit|merge|stash|checkout|switch|worktree)", "ritual")
        self.build = build(r"\b(cargo|nextest|xtask)\b", "build")
        self.build_hint = re.compile("|".join(extra["build"])) if extra["build"] else None
        self.script = build(r"\.py\b|\.sh\b", "script")
        self.docs_search = build(r"docs?/|\.md|\.mdc|README", "docs")
        self.docs_where = build(r"docs?/|\.md\b|\.mdc|README", "docs")
        self.logs = build(r"tool-results|/tasks/|\.output\b|\.log\b|/logs?/|nextest|/tmp/", "logs")


DEFAULT_PATTERNS = Patterns()


def norm_pattern(p: str) -> str:
    p = p.strip()
    p = p.replace(r"\b", "").replace(r"\<", "").replace(r"\>", "")
    p = p.replace(r"\(", "").rstrip("(")
    return p


def kind_of_pattern(raw: str) -> str:
    """def | ident | idents | text: what a search pattern looks for."""
    p = norm_pattern(raw)
    if DEF.match(p.replace(r"\s+", " ").replace(r"\s*", " ")):
        return "def"
    if IDENT.match(p):
        return "ident"
    parts = re.split(r"\\\||\|", p)
    parts = [x.strip().strip("()") for x in parts if x.strip()]
    if len(parts) > 1 and all(IDENT.match(x) or DEF.match(x) for x in parts):
        return "idents"
    return "text"


SEARCH_TAKES_VALUE = {
    "-A", "-B", "-C", "-g", "--glob", "-t", "--type", "-m", "--include", "--exclude",
    "--max-count", "--max-depth", "-d",
}


def split_search(cmd: str):
    """(pattern, rest-of-arguments) of a search command, or (None, '').

    `cmd` is one simple command, already cut at the first unquoted pipe or
    separator, so what follows a pipe is never fed to shlex and a pipe inside
    quotes stays in the pattern.
    """
    try:
        w = shlex.split(cmd, posix=True)
    except ValueError:
        return None, ""
    i = 0
    while i < len(w) and ("=" in w[i] and not w[i].startswith("-")):
        i += 1
    w = w[i:]
    if w[:2] == ["git", "grep"]:
        w = w[2:]
    elif w and w[0] in ("rg", "grep", "egrep", "fgrep", "ag"):
        w = w[1:]
    else:
        return None, ""
    pat, rest, j = None, [], 0
    while j < len(w):
        a = w[j]
        if a in ("-e", "--regexp") and j + 1 < len(w):
            pat = w[j + 1] if pat is None else pat
            j += 2
            continue
        if a in SEARCH_TAKES_VALUE:
            rest.append(w[j + 1] if j + 1 < len(w) else "")
            j += 2
            continue
        if a.startswith("-"):
            j += 1
            continue
        if pat is None:
            pat = a
        else:
            rest.append(a)
        j += 1
    return pat, " ".join(rest)


def search(pat, target, result, pats):
    if EMPTY_RESULT.match(result):
        result = ""
    lines = result.count("\n") + (1 if result and not result.endswith("\n") else 0)
    if pats.docs_search.search(target):
        return "search docs", {"lines": lines}
    return SEARCH_KIND[kind_of_pattern(str(pat))], {"lines": lines}


def classify(name, inp, result="", pats=DEFAULT_PATTERNS):
    """(category, details) of one tool call. The category never depends on result."""
    inp = inp or {}
    if name == "Read":
        p = inp.get("file_path") or ""
        if p.endswith(".rs"):
            return "read .rs", {"file": p, "offset": inp.get("offset"), "limit": inp.get("limit")}
        if p.endswith(DOC_EXT):
            return "read docs", {"file": p}
        return "read other", {"file": p}
    if name == "Grep":
        target = " ".join([inp.get("path") or "", inp.get("glob") or "", inp.get("type") or ""])
        return search(inp.get("pattern") or "", target, result, pats)
    if name == "Glob":
        return "list files", {}
    if name in ("Edit", "MultiEdit", "NotebookEdit"):
        return "edit", {"file": inp.get("file_path") or ""}
    if name == "Write":
        return "write", {"file": inp.get("file_path") or ""}
    if name in ("Agent", "Task", "SendMessage", "TaskOutput", "TaskStop"):
        return "agents", {}
    if name != "Bash":
        return "other tool", {}
    c = first_command(inp.get("command") or "")
    if re.match(r"^(\S+=\S+\s+)*(rg|grep|egrep|fgrep|ag|git grep)\b", c):
        pat, target = split_search(c)
        if pat is None:
            return "shell search (unparsed)", {}
        return search(pat, target, result, pats)
    m = re.match(r"^sed\s+-n\s+['\"]?(\d+)(?:,(\d+|\$))?p['\"]?\s+(\S+)", c)
    if m:
        a = int(m.group(1))
        b = int(m.group(2)) if m.group(2) and m.group(2) != "$" else a
        f = m.group(3)
        return ("read .rs" if f.endswith(".rs") else "read docs"), {"file": f, "a": a, "b": b}
    if re.match(r"^(cat|head|tail|awk|sed|less|nl)\b", c):
        f = next((x for x in c.split() if x.endswith(".rs")), None)
        return ("read .rs" if f else "read docs"), ({"file": f} if f else {})
    if pats.git_read.match(c) or (pats.git_read_hint and pats.git_read_hint.search(c)):
        return "git read", {}
    if re.match(r"^(find|ls|wc|tree|du|stat|file)\b", c):
        return "list files", {}
    if pats.ritual.search(c):
        return "ritual (commit, ledger, merge)", {}
    if pats.build.search(c):
        return "build, test, lint", {}
    if pats.script.search(c):
        return "script", {}
    return "shell other", {}


def where(text: str, pats) -> str:
    """The kind of place a read or search points at."""
    if pats.logs.search(text):
        return "logs and saved output"
    if re.search(r"\.cargo/registry|rustlib", text):
        return "third-party code"
    if pats.docs_where.search(text):
        return "docs and registers"
    if re.search(r"crates/|\.rs\b|xtask|src/", text):
        return "project code"
    return "unknown"


# --- transcripts ---------------------------------------------------------------


def result_text(c) -> str:
    r = c.get("content")
    if isinstance(r, str):
        return r
    if isinstance(r, list):
        return "\n".join(x.get("text", "") for x in r if isinstance(x, dict))
    return ""


class Transcript:
    """turns: one per assistant message (or a compaction marker {"compact": True}).

    A turn is {id, usage, tools: [(name, input, tool_use_id)], first, last,
    after_result}: first/last are the timestamps of its first and last record,
    after_result the timestamp of the latest tool result seen before it.
    results: tool_use_id -> text; result_ts, tool_ts: tool_use_id -> timestamp.
    session: the session key (Context.transcripts sets it), shared by a main log
    and the logs of its subagents.
    """

    def __init__(self):
        self.turns, self.results, self.result_ts, self.tool_ts = [], {}, {}, {}
        self.session = ""

    def real_turns(self):
        return sum(1 for t in self.turns if t.get("id"))


def load(path, since="", until="") -> Transcript:
    tr = Transcript()
    by_id, seen_tools, last_res = {}, set(), None
    with open(path, encoding="utf-8", errors="ignore") as f:
        for line in f:
            try:
                d = json.loads(line)
            except ValueError:
                continue
            if not isinstance(d, dict) or d.get("type") == "api-request-blob":
                continue
            ts = d.get("timestamp") or ""
            if ts and ((since and ts < since) or (until and ts >= until)):
                continue
            m = d.get("message") or {}
            if d.get("isCompactSummary") or d.get("type") == "summary":
                tr.turns.append({"id": None, "compact": True, "tools": [], "usage": {}})
                continue
            cont = m.get("content")
            if m.get("role") == "assistant" and m.get("id"):
                t = by_id.get(m["id"])
                if t is None:
                    t = {"id": m["id"], "usage": m.get("usage") or {}, "tools": [],
                         "first": ts, "after_result": last_res}
                    by_id[m["id"]] = t
                    tr.turns.append(t)
                t["last"] = ts or t.get("last", "")
                if isinstance(cont, list):
                    for c in cont:
                        if isinstance(c, dict) and c.get("type") == "tool_use" and c.get("id") not in seen_tools:
                            seen_tools.add(c.get("id"))
                            t["tools"].append((c.get("name", ""), c.get("input") or {}, c.get("id")))
                            tr.tool_ts[c.get("id")] = ts
            elif isinstance(cont, list):
                for c in cont:
                    if isinstance(c, dict) and c.get("type") == "tool_result":
                        tr.results[c.get("tool_use_id")] = result_text(c)
                        tr.result_ts[c.get("tool_use_id")] = ts
                        last_res = ts or last_res
    return tr


def parse_ts(s):
    try:
        return dt.datetime.fromisoformat(s.replace("Z", "+00:00"))
    except (ValueError, AttributeError):
        return None


def week_of(ts):
    try:
        y, w, _ = dt.date.fromisoformat(ts[:10]).isocalendar()
    except ValueError:
        return None
    return f"{y}-W{w:02d}"


class Context:
    def __init__(self, args):
        self.args = args
        self.pats = Patterns(args.hint)
        self.allow = Allow(args.allow) if args.allow else None
        self.root = os.path.expanduser(args.project)
        self.files = sorted(glob.glob(os.path.join(glob.escape(self.root), "**", "*.jsonl"), recursive=True))

    def transcripts(self):
        """(bucket, Transcript) for every file with a record in the period."""
        for path in self.files:
            tr = load(path, self.args.since, self.args.until or "")
            if not tr.turns:
                continue
            rel = os.path.relpath(path, self.root).replace(os.sep, "/")
            tr.session = rel.split("/subagents/")[0].removesuffix(".jsonl")
            if "/subagents/" not in "/" + rel:
                bucket = "main session"
            else:
                bucket = "long subagent (100+ turns)" if tr.real_turns() >= 100 else "short subagent"
            yield bucket, tr


# --- small helpers for the reports ---------------------------------------------


def pct(a, b):
    return 100 * a / b if b else 0.0


def pick(sorted_values, q):
    return sorted_values[min(int(len(sorted_values) * q), len(sorted_values) - 1)]


def as_int(v, default=0):
    try:
        return int(v)
    except (TypeError, ValueError):
        return default


def usage_of(t):
    u = t["usage"]
    return as_int(u.get("cache_read_input_tokens")), as_int(u.get("cache_creation_input_tokens"))


# --- section turns ---------------------------------------------------------------


def sec_turns(ctx):
    cost, ncalls, nbytes = collections.Counter(), collections.Counter(), collections.Counter()
    bucket_cost = collections.defaultdict(collections.Counter)
    line_counts = collections.defaultdict(list)
    per_turn = collections.Counter()
    per_turn_b = collections.defaultdict(collections.Counter)
    chains, range_sizes = [], []
    all_cache = turns_total = nav_after = nav_after_cost = transcripts = 0
    read_lines = overlap_lines = extend = rs_reads = 0
    for bucket, tr in ctx.transcripts():
        transcripts += 1
        prev_cats, chain = None, 0
        edited = collections.defaultdict(int)
        recent = collections.defaultdict(list)
        ranges = collections.defaultdict(list)
        for idx, t in enumerate(tr.turns):
            if t.get("compact"):
                prev_cats = None
                continue
            cr, _ = usage_of(t)
            all_cache += cr
            turns_total += 1
            if prev_cats:
                share = cr / len(prev_cats)
                for c in prev_cats:
                    cost[c] += share
                    bucket_cost[bucket][c] += share
                if all(c in NAV for c in prev_cats):
                    nav_after += 1
                    nav_after_cost += cr
            else:
                cost["after a prompt or text"] += cr
                bucket_cost[bucket]["after a prompt or text"] += cr
            cats = []
            for name, inp, uid in t["tools"]:
                res = tr.results.get(uid, "")
                cat, det = classify(name, inp, res, ctx.pats)
                cats.append(cat)
                ncalls[cat] += 1
                nbytes[cat] += len(res.encode())
                if "lines" in det:
                    line_counts[cat].append(det["lines"])
                f = det.get("file")
                if cat in ("edit", "write") and f:
                    edited[os.path.basename(f)] += 1
                if cat == "read .rs" and f:
                    key = os.path.basename(f)
                    a, b = det.get("a"), det.get("b")
                    if a is None and det.get("offset") is not None:
                        a = as_int(det["offset"]) or 1
                        b = a + (as_int(det.get("limit")) or 2000)
                    if a is None:
                        a, b = 1, res.count("\n") + 1
                    size = max(0, b - a + 1)
                    read_lines += size
                    range_sizes.append(size)
                    rs_reads += 1
                    ov = 0
                    for x, y, stamp in ranges[key]:
                        if stamp == edited[key]:
                            ov = max(ov, max(0, min(b, y) - max(a, x) + 1))
                    overlap_lines += min(ov, size)
                    if any(
                        stamp == edited[key] and 0 <= a - y <= 5 and idx - tn <= 6
                        for (x, y, stamp), tn in zip(ranges[key], recent[key])
                    ):
                        extend += 1
                    ranges[key].append((a, b, edited[key]))
                    recent[key].append(idx)
            if cats and all(c in NAV for c in cats):
                chain += 1
                per_turn[min(len(cats), 6)] += 1
                per_turn_b[bucket][min(len(cats), 6)] += 1
            elif cats or chain:
                if chain:
                    chains.append(chain)
                chain = 0
            prev_cats = cats or None
        if chain:
            chains.append(chain)

    print(f"transcripts {transcripts}, turns {turns_total}, cache read {all_cache} tokens")
    if not all_cache:
        print("no cache read in the period")
        return
    print("\n== cache read caused by the previous step's tools")
    for c, v in cost.most_common():
        print(f"{pct(v, all_cache):5.1f}%  {c:32} calls {ncalls[c]:6}  result MB {nbytes[c] / 1e6:7.1f}")
    print(
        f"\nturns that follow navigation only: {pct(nav_after, turns_total):.1f}% of turns, "
        f"{pct(nav_after_cost, all_cache):.1f}% of cache read"
    )
    if chains:
        chains.sort()
        tot = sum(chains)
        print(
            f"navigation chains: {len(chains)}, median {pick(chains, .5)}, p90 {pick(chains, .9)}, "
            f"max {chains[-1]}, share of nav turns in chains of 5+: {pct(sum(c for c in chains if c >= 5), tot):.0f}%"
        )
    print("\n== search result size in lines")
    for c, v in line_counts.items():
        v = sorted(v)
        print(
            f"{c:32} n {len(v):6} median {pick(v, .5):5} p90 {pick(v, .9):5}  "
            f"0 hits {pct(sum(1 for x in v if x == 0), len(v)):4.1f}%  "
            f"over 50 lines {pct(sum(1 for x in v if x > 50), len(v)):4.1f}%"
        )
    print("\n== reads of .rs")
    if range_sizes:
        range_sizes.sort()
        print(f"reads {rs_reads}, lines {read_lines}, median range {pick(range_sizes, .5)}, p90 {pick(range_sizes, .9)}")
        print(f"lines re-read with no edit of the file between: {pct(overlap_lines, read_lines):.1f}%")
        print(f"reads that continue the previous window within 6 turns: {pct(extend, rs_reads):.1f}%")
    else:
        print("none")
    print("\n== by agent bucket, share of the bucket's cache read")
    for b, cnt in bucket_cost.items():
        s = sum(cnt.values())
        top = ", ".join(f"{c} {pct(v, s):.0f}%" for c, v in cnt.most_common(7))
        print(f"{b}: {pct(s, all_cache):.0f}% of all. {top}")
    print("\n== calls per navigation-only turn")
    tot = sum(per_turn.values())
    if tot:
        mean = sum(k * v for k, v in per_turn.items()) / tot
        print("all:", {k: f"{pct(v, tot):.0f}%" for k, v in sorted(per_turn.items())}, "mean", round(mean, 2))
        for b, cnt in per_turn_b.items():
            t2 = sum(cnt.values())
            mean = sum(k * v for k, v in cnt.items()) / t2
            print(b, {k: f"{pct(v, t2):.0f}%" for k, v in sorted(cnt.items())}, "mean", round(mean, 2))
    else:
        print("none")


# --- section targets -------------------------------------------------------------


def sec_targets(ctx):
    cost, total = collections.Counter(), 0
    for _, tr in ctx.transcripts():
        prev = None
        for t in tr.turns:
            if t.get("compact"):
                prev = None
                continue
            cr, _ = usage_of(t)
            total += cr
            if prev:
                for k in prev:
                    cost[k] += cr / len(prev)
            cur = []
            for name, inp, uid in t["tools"]:
                cat, _ = classify(name, inp, tr.results.get(uid, ""), ctx.pats)
                if cat.startswith(("search", "read", "shell search")):
                    kind = "search" if cat.startswith(("search", "shell")) else "read"
                    if name == "Read":
                        target = inp.get("file_path") or ""
                    elif name == "Grep":
                        target = (inp.get("path") or "") + " " + (inp.get("glob") or "")
                    else:
                        target = (inp.get("command") or "")[:400]
                    cur.append((kind, where(target, ctx.pats)))
                else:
                    cur.append(("other", "other"))
            prev = cur or None
    print(f"cache read {total} tokens; share caused by the previous step's reads and searches, by what they point at")
    for k, v in sorted(cost.items(), key=lambda x: -x[1]):
        if k[0] != "other":
            print(f"{pct(v, total):5.1f}%  {k[0]:7} {k[1]}")


# --- section weeks ---------------------------------------------------------------

NEEDS_ALLOW = "needs --allow <settings.json>: no permission rules were given, so coverage is not judged"
CLASSES = ("cargo/test", "python", "git", "other")


def command_class(ctx, cmd):
    """What a command line runs, judged outside quotes and heredoc bodies."""
    bare = scan(cmd).bare
    if ctx.pats.build.search(bare):
        return "cargo/test"
    if re.search(r"\bpython3?\b", bare):
        return "python"
    if re.search(r"\bgit\b", bare):
        return "git"
    return "other"


def sec_weeks(ctx):
    allow = ctx.allow
    nav = collections.defaultdict(collections.Counter)
    bash = collections.defaultdict(collections.Counter)
    waits = collections.defaultdict(list)
    who, first_unc = collections.Counter(), collections.Counter()
    with_result = 0
    for bucket, tr in ctx.transcripts():
        for t in tr.turns:
            if t.get("compact") or not t.get("id"):
                continue
            if bucket.startswith("long"):
                wk = week_of(t.get("first") or "")
                if wk:
                    w = nav[wk]
                    w["turns"] += 1
                    cats = [classify(n, i, "", ctx.pats)[0] for n, i, _ in t["tools"]]
                    if cats and all(c in NAV for c in cats):
                        w["nav"] += 1
                        w["calls"] += len(cats)
                        for n, i, uid in t["tools"]:
                            w["ops"] += operations(i.get("command") or "") if n == "Bash" else 1
                            w["bytes"] += len(tr.results.get(uid, "").encode())
            for name, inp, uid in t["tools"]:
                if name != "Bash":
                    continue
                cmd = inp.get("command") or ""
                wk = week_of(tr.tool_ts.get(uid) or "")
                if not wk:
                    continue
                w = bash[wk]
                w["calls"] += 1
                shape, parts = shape_of(cmd)
                bad = allow.uncovered(parts) if allow and shape == "chain" else []
                if shape in ("heredoc", "substitution", "loop"):
                    w["complex"] += 1
                elif shape == "chain" and allow:
                    w["chain_unc" if bad else "chain_cov"] += 1
                if uid not in tr.results:
                    continue
                with_result += 1
                form = shape if shape in ("heredoc", "substitution", "loop") else ("chain with an uncovered part" if bad else None)
                if form is None:
                    continue
                who["subagent" if bucket != "main session" else "main"] += 1
                if bad:
                    first_unc[tool_class(bad[0])] += 1
                t0, t1 = parse_ts(tr.tool_ts.get(uid)), parse_ts(tr.result_ts.get(uid))
                key = (form, command_class(ctx, cmd))
                waits[key].append((t1 - t0).total_seconds() if t0 and t1 else None)

    print(f"== long subagents (100+ turns) by ISO week; weeks under {ctx.args.min_week} turns left out")
    print("week      turns  nav turns  calls/nav  ops/nav  KB/nav")
    for k, w in sorted(nav.items()):
        if w["turns"] < ctx.args.min_week:
            continue
        n = max(w["nav"], 1)
        print(
            f"{k} {w['turns']:6}  {pct(w['nav'], w['turns']):7.0f}%  {w['calls'] / n:9.2f}  "
            f"{w['ops'] / n:7.2f}  {w['bytes'] / n / 1024:6.1f}"
        )
    print(f"\n== Bash calls of all agents by ISO week; weeks under {ctx.args.min_week} calls left out")
    if allow:
        print("week      calls  covered chains  uncovered chains  heredoc, $( ), loop")
    else:
        print("week      calls  heredoc, $( ), loop")
    for k, w in sorted(bash.items()):
        n = w["calls"]
        if n < ctx.args.min_week:
            continue
        if allow:
            print(
                f"{k} {n:6}  {pct(w['chain_cov'], n):13.0f}%  {pct(w['chain_unc'], n):15.1f}%  {pct(w['complex'], n):18.1f}%"
            )
        else:
            print(f"{k} {n:6}  {pct(w['complex'], n):18.1f}%")
    risky = sum(len(v) for v in waits.values())
    if not allow:
        print("chains covered / uncovered: " + NEEDS_ALLOW)
    print(f"\n== risky forms among {with_result} Bash calls that got a result: {risky} ({pct(risky, with_result):.1f}%)")
    print(f"by agent: {dict(who)}")
    print("count  median wait (s)  form                          class")
    for key, v in sorted(waits.items(), key=lambda kv: -len(kv[1])):
        known = sorted(x for x in v if x is not None)
        med = f"{pick(known, .5):15.1f}" if known else f"{'-':>15}"
        print(f"{len(v):5}  {med}  {key[0]:29} {key[1]}")
    if first_unc:
        total = sum(first_unc.values())
        print("program of the first uncovered part, over the chains with an uncovered part:",
              ", ".join(f"{k} {pct(v, total):.0f}%" for k, v in first_unc.most_common()))


# --- section expiry --------------------------------------------------------------

TRIVIAL = {
    "read .rs", "read docs", "read other", "edit", "write", "list files", "git read",
    "search: definition", "search: one identifier", "search: several identifiers",
    "search: text or regex", "search docs", "shell search (unparsed)",
}


def rewrite_kind(cats):
    if not cats:
        return "no tool: prompt or model pause"
    if all(c in TRIVIAL for c in cats):
        return "trivial tools only (read, edit, search, git read)"
    if any(c == "build, test, lint" for c in cats):
        return "build, test, lint"
    if any(c == "agents" for c in cats):
        return "waiting for a subagent"
    return "script, ritual or other shell"


def sec_expiry(ctx):
    a = ctx.args
    ev, wr, by_bucket = collections.Counter(), collections.Counter(), collections.Counter()
    gaps = collections.defaultdict(list)
    net = {}                       # subagent bucket -> [base write, rewrite write, turns]
    lat = []
    total_write = total_read = n_turns = 0
    after_compact = after_compact_write = 0
    for bucket, tr in ctx.transcripts():
        sub = bucket != "main session"
        prev, compacted = None, False
        for t in tr.turns:
            if t.get("compact"):
                compacted = True
                continue
            cr, cw = usage_of(t)
            total_write += cw
            total_read += cr
            n_turns += 1
            rewrite = prev is not None and cw > a.rewrite_min and cw > cr
            if rewrite and compacted:
                after_compact += 1
                after_compact_write += cw
            compacted = False
            if sub:
                row = net.setdefault("long" if bucket.startswith("long") else "short", [0, 0, 0])
                row[2] += 1
                row[1 if rewrite else 0] += cw
                g0, g1 = parse_ts(t.get("first")), parse_ts(t.get("after_result"))
                if prev is not None and g0 and g1 and 0 <= (g0 - g1).total_seconds() < 900:
                    lat.append((g0 - g1).total_seconds())
            if rewrite:
                kind = rewrite_kind([classify(n, i, "", ctx.pats)[0] for n, i, _ in prev["tools"]])
                ends = [parse_ts(tr.result_ts.get(u)) for _, _, u in prev["tools"]]
                ends = [e for e in ends if e]
                last = parse_ts(prev.get("last"))
                ev[kind] += 1
                wr[kind] += cw
                by_bucket["subagent" if sub else "main"] += cw
                if ends and last:
                    gaps[kind].append((max(ends) - last).total_seconds())
            prev = t
    print(f"turns {n_turns}, cache write {total_write / 1e6:.1f} Mtok, cache read {total_read / 1e6:.1f} Mtok")
    tw = sum(wr.values())
    print(
        f"\n== cache rewrites after a pause: a turn that writes over {a.rewrite_min} tokens and more than it reads, "
        f"after a turn of the same transcript"
    )
    print(
        f"{sum(ev.values())} events, {tw / 1e6:.1f} Mtok written = {pct(tw, total_write):.0f}% of all cache writes; "
        f"by agent Mtok {({k: round(v / 1e6, 1) for k, v in by_bucket.items()})}"
    )
    for k, v in wr.most_common():
        g = sorted(gaps[k])
        med = pick(g, .5) if g else 0
        over = sum(1 for x in g if x >= a.ttl)
        print(
            f"{pct(v, tw):5.1f}%  {k:52} events {ev[k]:5}  median tool wait {med:7.0f}s  "
            f"tool wait >= {a.ttl:g} s: {over}"
        )
    print(
        f"of the events {after_compact} ({after_compact_write / 1e6:.1f} Mtok) come right after a compaction marker; "
        f"they are counted above, though a compaction rewrites the cache without any pause"
    )
    print(
        f"\n== subagent writes at API prices (an equivalent in dollars, not spend). Defaults, set with --price-*: "
        f"5-minute write ${a.price_write_5m}/Mtok, 1-hour write ${a.price_write_1h}/Mtok, read ${a.price_read}/Mtok. "
        f"'now': every write is a 5-minute write; 'with 1h': the rewrites become reads, the rest are 1-hour writes."
    )
    tot_now = tot_hour = 0.0
    for b in ("long", "short"):
        if b not in net:
            continue
        base, exp, n = net[b]
        now = (base + exp) / 1e6 * a.price_write_5m
        hour = base / 1e6 * a.price_write_1h + exp / 1e6 * a.price_read
        tot_now += now
        tot_hour += hour
        print(
            f"  {b:5} turns {n:6}  write Mtok base {base / 1e6:6.1f} rewrite {exp / 1e6:6.1f}  "
            f"now ${now:6.0f}  with 1h ${hour:6.0f}  change {hour - now:+6.0f}"
        )
    print(f"  all subagents: now ${tot_now:.0f}, with 1h ${tot_hour:.0f}")
    if lat:
        lat.sort()
        print(f"  time from tool result to next model reply: median {pick(lat, .5):.1f}s p90 {pick(lat, .9):.1f}s")


# --- section cargo ---------------------------------------------------------------

CARGO_VERBS = r"cargo\s+(?:\+\S+\s+)?(?P<verb>test|nextest|clippy|build|check|doc|xtask|fmt)\b"
# the runner, `cargo dacc run <verb>`: seen without a --hint, unlike a project's own wrapper
RUNNER_VERBS = ("test", "nextest", "check", "clippy")
# the only key `cargo dacc run` takes before the verb is `--format X` (run_args.rs); `cargo +toolchain` is as for cargo
RUNNER = (r"cargo\s+(?:\+\S+\s+)?dacc\s+run\s+(?:--format\s+\S+\s+)?(?P<runner>"
          + "|".join(RUNNER_VERBS) + r")\b")
SCRIPT_RUN = re.compile(r"\.(?:sh|py)\b")
NAMES_TEST = re.compile(r"\b(?:cargo|nextest|tests?|clippy|gate)\b")
FILTER = re.compile(r"\|\s*(tail|head|grep|rg|sed|awk|cut)\b")
# a redirect to a file; not 2>&1, not >&2, not a discard into /dev/null
TO_FILE = re.compile(r"(?:^|\s)\d?>>?\s*(?!&|/dev/null\b)\S|\btee\b")


SHELL_C = re.compile(r"""\b(?:ba|z)?sh\s+-c\s+(?:'([^']*)'|"((?:[^"\\]|\\.)*)")""")


def bare_text(cmd):
    """The command line outside quotes, plus the same of a `sh -c '...'` payload."""
    text = scan(cmd).bare
    for m in SHELL_C.finditer(cmd):
        text += " ; " + scan(m.group(1) or m.group(2) or "").bare
    return text


def run_regex(hint, with_runner=False):
    """What counts as a cargo run in a command line; --hint build=... adds a wrapper (as an alternative)."""
    head = f"(?:{RUNNER}|{CARGO_VERBS})" if with_runner else CARGO_VERBS
    return re.compile(r"\b" + head + (("|" + hint.pattern) if hint else ""))


def names_test_script(bare):
    """A script that names a test or the gate (the line must have no cargo run of its own)."""
    return bool(SCRIPT_RUN.search(bare) and NAMES_TEST.search(bare))


def sec_cargo(ctx):
    allow = ctx.allow
    tot, verbs, via = collections.Counter(), collections.Counter(), collections.Counter()
    cover = collections.Counter()
    hint = ctx.pats.build_hint
    run_rx = run_regex(hint)
    cost = all_c = 0
    for _, tr in ctx.transcripts():
        prev = False
        for t in tr.turns:
            if t.get("compact"):
                prev = False
                continue
            cr, _ = usage_of(t)
            all_c += cr
            if prev:
                cost += cr
            prev = False
            for name, inp, uid in t["tools"]:
                if name != "Bash":
                    continue
                cmd = inp.get("command") or ""
                bare = bare_text(cmd)
                m = run_rx.search(bare)
                if not m:
                    if names_test_script(bare):
                        via["a script that names a test or gate"] += 1
                    continue
                prev = True
                tot["runs"] += 1
                verbs[m.group("verb") or "wrapper"] += 1
                via["through a wrapper" if hint and hint.search(bare) else "plain cargo"] += 1
                if "nextest" in bare:
                    tot["nextest"] += 1
                if FILTER.search(bare):
                    tot["output filtered by a pipe"] += 1
                if operations(cmd) > 1:
                    tot["chained with && || ; or a newline"] += 1
                if TO_FILE.search(bare):
                    tot["output redirected to a file"] += 1
                if inp.get("run_in_background"):
                    tot["in the background"] += 1
                if allow:
                    shape, parts = shape_of(cmd)
                    if shape in ("heredoc", "substitution", "loop"):
                        cover[shape] += 1
                    elif allow.uncovered(parts):
                        cover["chain with an uncovered part" if shape == "chain" else "single command, not covered"] += 1
                    else:
                        cover["covered"] += 1
    runs = tot["runs"]
    print(f"cargo runs: {runs}")
    for k in ("nextest", "output filtered by a pipe", "chained with && || ; or a newline",
              "output redirected to a file", "in the background"):
        print(f"  {k}: {tot[k]} ({pct(tot[k], runs):.0f}%)")
    print("verbs:", ", ".join(f"{k} {v}" for k, v in verbs.most_common()) or "none")
    print("how:", ", ".join(f"{k} {v}" for k, v in via.most_common()) or "none")
    if allow:
        print("permission rules:", ", ".join(f"{k} {v}" for k, v in cover.most_common()) or "none")
    else:
        print("permission rules: " + NEEDS_ALLOW)
    print(f"cache read after turns that ran cargo: {pct(cost, all_c):.1f}% of {all_c} tokens")


# --- section runner ---------------------------------------------------------------

RUN_CLASSES = ("runner", "wrapper", "raw cargo")
# the common look of a refusal by a hook; not the text of any one project's hook
HOOK_REFUSAL = re.compile(r"^\s*PreToolUse:.*hook error", re.S)
HEREDOC_OP = re.compile(r"""(?<!<)<<(?!<)(-?)\s*(?:'([^']+)'|"([^"]+)"|\\?(\w+))""")
SCRIPT_INTERPRETERS = ("python3", "python", "bash", "sh", "source", ".")
SHELL_PREFIXES = ("do", "then", "else", "!", "{", "time", "nohup", "exec", "command")
DURATION = re.compile(r"\d+(?:\.\d+)?[smhd]?$")
# an interpreter flag that means code, not a file: -c (also in a cluster such as -lc), -m, a lone -
CODE_FLAG = re.compile(r"-(?:m|[a-zA-Z]*c)?$")
SCRIPT_PATH = re.compile(r"\.(?:sh|py)$")


def run_class(bare, verb_rx, hint):
    """(verb, class) of a command line that runs test, nextest, check or clippy; None if it does not.

    One line is one run: the first run of the four verbs decides the verb and the
    class, a second run on the same line is not seen. The class: the runner
    `cargo dacc run <verb>`; a wrapper, when --hint build=... matches anywhere in
    the line; otherwise raw cargo. A line with only a wrapper and no verb is not a run.
    """
    for m in verb_rx.finditer(bare):
        verb = m.group("runner") or m.group("verb")
        if verb in RUNNER_VERBS:
            if m.group("runner"):
                return verb, RUN_CLASSES[0]
            return verb, RUN_CLASSES[1] if hint and hint.search(bare) else RUN_CLASSES[2]
    return None


def strip_heredocs(cmd):
    """The command line without `<<MARKER` operators and the bodies they take (to the line of the marker).

    `scan` stops at a heredoc, so what follows the body is lost to bare_text; this
    gives the rest back. `<<-` ends on the marker after tabs; quoted markers are
    taken; a `<<` inside quotes of its own line is not an operator.
    """
    out, pending = [], []

    def cut(m, line):
        if not scan(line[: m.end()]).heredoc:
            return m.group(0)
        pending.append((m.group(2) or m.group(3) or m.group(4), bool(m.group(1))))
        return ""

    for line in cmd.split("\n"):
        if pending:
            marker, dash = pending[0]
            if (line.lstrip("\t") if dash else line).rstrip("\r") == marker:
                pending.pop(0)
            continue
        out.append(HEREDOC_OP.sub(lambda m: cut(m, line), line))
    return "\n".join(out)


def strip_prefixes(words):
    """The words of a simple command without what only wraps it: shell words, timeout, nice, env."""
    while words:
        head, rest = words[0], words[1:]
        if head in SHELL_PREFIXES:
            words = rest
        elif head == "timeout":
            while rest and rest[0].startswith("-"):
                rest = rest[2:] if rest[0] in ("-s", "-k") else rest[1:]
            words = rest[1:] if rest and DURATION.match(rest[0]) else rest
        elif head == "nice":
            words = rest[2:] if rest[:1] == ["-n"] else [w for i, w in enumerate(rest) if i or not w.startswith("-")]
        elif head == "env":
            while rest and (rest[0].startswith("-") or ENV_ASSIGN.match(rest[0] + " ")):
                rest = rest[2:] if rest[0] in ("-u", "-C", "-S") else rest[1:]
            words = rest
        else:
            return words
    return words


def launched_script(cmd):
    """Some part of the line runs a *.sh or *.py by its path or through an interpreter.

    The line is already a script by the rule of the cargo section (it names a test or gate somewhere), so the word
    may stand in another part: this tells running such a file from reading or editing it. Before the path:
    prefixes (strip_prefixes), an interpreter (also `source` and `.`) and its flags; not a script by path when a
    flag means code (`-c`, `-m`, a lone `-`: the code is not in a file).
    """
    for _, part in scan(cmd).parts:
        words = strip_prefixes(ENV_ASSIGN.sub("", part).split())
        if words and words[0] in SCRIPT_INTERPRETERS:
            interpreter, words = words[0], words[1:]
            while interpreter not in ("source", ".") and words and words[0].startswith("-"):
                if CODE_FLAG.match(words[0]):
                    words = []
                else:
                    words = words[1:]
        if words and SCRIPT_PATH.search(words[0].strip("'\"")):
            return True
    return False


def per_class(counter):
    return ", ".join(f"{cls} {counter[cls]}" for cls in RUN_CLASSES)


def sec_runner(ctx):
    hint = ctx.pats.build_hint
    verb_rx = run_regex(None, True)
    any_rx = run_regex(hint, True)
    by_verb = {v: collections.Counter() for v in RUNNER_VERBS}
    how = collections.Counter()           # measure -> runs with it
    how_class = collections.defaultdict(collections.Counter)
    after_heredoc, refused = collections.Counter(), collections.Counter()
    scripts = by_path = repeats = no_verb = 0
    seen = collections.defaultdict(set)   # session -> command texts of runs
    for _, tr in ctx.transcripts():
        for t in tr.turns:
            if t.get("compact"):
                continue
            for name, inp, uid in t["tools"]:
                if name != "Bash":
                    continue
                cmd = inp.get("command") or ""
                bare = bare_text(cmd)
                found = run_class(bare, verb_rx, hint)
                # the line without heredoc bodies, where `scan` stopped; the run after a body is `after`
                heredoc = not found and scan(cmd).heredoc
                rest = strip_heredocs(cmd) if heredoc else cmd
                after = run_class(bare_text(rest), verb_rx, hint) if heredoc else None
                if HOOK_REFUSAL.search(tr.results.get(uid, "")):
                    if found or after:
                        refused[(found or after)[1]] += 1
                    continue
                if not found:
                    if after:
                        after_heredoc[after[1]] += 1
                    elif hint and hint.search(bare):
                        no_verb += 1
                    if not any_rx.search(bare) and names_test_script(bare):
                        scripts += 1
                        by_path += launched_script(rest)
                    continue
                verb, cls = found
                by_verb[verb][cls] += 1
                for key, hit in (("chained", operations(cmd) > 1), ("to a file", bool(TO_FILE.search(bare)))):
                    if hit:
                        how[key] += 1
                        how_class[key][cls] += 1
                text = cmd.strip()
                if text in seen[tr.session]:
                    repeats += 1
                seen[tr.session].add(text)
    total = collections.Counter()
    for c in by_verb.values():
        total.update(c)
    runs = sum(total.values())
    per100 = lambda n: 100 * n / runs if runs else 0.0
    print(f"runs of test, nextest, check, clippy: {runs}")
    if not hint:
        print("  wrapper: none counted, needs --hint 'build=REGEX': without it a run outside the runner is raw cargo")
    print("through the runner (cargo dacc run), by verb:")
    for verb, c in [*by_verb.items(), ("all", total)]:
        n = sum(c.values())
        print(f"  {verb}: {c['runner']} of {n} = {pct(c['runner'], n):.0f}%"
              f"  (wrapper {c['wrapper']}, raw cargo {c['raw cargo']})")
    for key, label in (("chained", "chained with && || ; or a newline"), ("to a file", "output redirected to a file by hand")):
        split = ", ".join(f"{cls} {how_class[key][cls]} of {total[cls]}" for cls in RUN_CLASSES)
        print(f"{label}: {how[key]} of {runs} = {pct(how[key], runs):.0f}%  ({split})")
    for label, n in (("one-off scripts that name a test or gate", scripts),
                     ("repeats of the same command in one session (a main log with its subagents)", repeats)):
        print(f"{label}: {n} of {runs} runs = {per100(n):.1f} per 100 runs")
    print("beyond the measures above (what the parse of the cargo section does not see or count):")
    print(f"  scripts among them run by their path or an interpreter: {by_path} of {runs} runs = {per100(by_path):.1f} per 100 runs")
    if hint:
        print(f"  wrapper calls with no verb in the line: {no_verb}")
    print(f"  runs after a heredoc body: {sum(after_heredoc.values())} ({per_class(after_heredoc)})")
    print(f"  refused by a PreToolUse hook before running: {sum(refused.values())} ({per_class(refused)})")


# --- section batch ---------------------------------------------------------------

STOP_WORDS = ("grep", "sed", "head", "tail", "include", "crates", "type", "glob")


def key_words(name, inp):
    """Words the next call needs: a file base name or the searched identifier."""
    if name in ("Read", "Edit", "Write"):
        return [os.path.basename(inp.get("file_path") or "")]
    if name == "Grep":
        return re.findall(r"[A-Za-z_][A-Za-z0-9_]{3,}", inp.get("pattern") or "")
    c = first_command(inp.get("command") or "")
    f = [os.path.basename(x) for x in c.split() if re.search(r"\.\w{1,4}$", x)]
    if f:
        return f
    return [w for w in re.findall(r"[A-Za-z_][A-Za-z0-9_]{3,}", c) if w not in STOP_WORDS]


def sec_batch(ctx):
    pairs = indep = cost_indep = total = navturns = 0
    context = []
    for bucket, tr in ctx.transcripts():
        if not bucket.startswith("long"):
            continue
        prev = None
        for t in tr.turns:
            if t.get("compact"):
                prev = None
                continue
            cr, _ = usage_of(t)
            total += cr
            cats = [classify(n, i, tr.results.get(u, ""), ctx.pats)[0] for n, i, u in t["tools"]]
            nav = bool(cats) and all(c in NAV for c in cats)
            if nav:
                navturns += 1
                context.append(cr)
            if nav and prev is not None:
                pairs += 1
                words = [w for n, i, _ in t["tools"] for w in key_words(n, i)]
                if not any(w and w in prev for w in words):
                    indep += 1
                    cost_indep += cr
            prev = "\n".join(tr.results.get(u, "") + " " + str(i) for _, i, u in t["tools"]) if nav else None
    if not navturns:
        print("no navigation turns of long subagents in the period")
        return
    context.sort()
    print(
        f"long subagents: navigation turns {navturns}, median context {pick(context, .5) / 1000:.0f}k tokens, "
        f"consecutive navigation pairs {pairs}"
    )
    print(
        f"next call names nothing from the previous step (could have gone in the same message): "
        f"{indep} = {pct(indep, pairs):.0f}% of pairs"
    )
    print(f"cache read of those turns: {pct(cost_indep, total):.1f}% of long-subagent cache read")


# --- arguments ---------------------------------------------------------------------

SECTIONS = {
    "turns": sec_turns,
    "targets": sec_targets,
    "weeks": sec_weeks,
    "expiry": sec_expiry,
    "cargo": sec_cargo,
    "runner": sec_runner,
    "batch": sec_batch,
}


def iso_date(value):
    try:
        dt.datetime.fromisoformat(value)
    except ValueError:
        raise argparse.ArgumentTypeError(f"not an ISO date or date-time: {value!r}")
    return value


def parser():
    p = argparse.ArgumentParser(
        description="Measures by turn over Claude Code session transcripts. Prints numbers and classes only.",
    )
    p.add_argument("section", choices=list(SECTIONS))
    p.add_argument("--project", required=True, help="directory with the session *.jsonl files, subagents included")
    p.add_argument("--since", required=True, type=iso_date, help="first moment of the period (ISO date or date-time)")
    p.add_argument("--until", type=iso_date, help="end of the period, exclusive (ISO date or date-time)")
    p.add_argument("--allow", action="append", default=[], metavar="SETTINGS.json",
                   help="settings file with permissions.allow rules; may be repeated (sections weeks, cargo)")
    p.add_argument("--hint", action="append", default=[], metavar="NAME=REGEX",
                   help="a project's own names added to a built-in pattern; NAME is one of " + ", ".join(HINT_NAMES))
    p.add_argument("--min-week", type=int, default=300, help="weeks with fewer turns or calls are left out (default 300)")
    p.add_argument("--ttl", type=float, default=300.0, help="cache entry lifetime in seconds (default 300)")
    p.add_argument("--rewrite-min", type=int, default=30000, help="smallest cache write counted as a rewrite, tokens (default 30000)")
    p.add_argument("--price-write-5m", type=float, default=2.5, help="API-equivalent $ per Mtok, 5-minute cache write (default 2.5)")
    p.add_argument("--price-write-1h", type=float, default=4.0, help="API-equivalent $ per Mtok, 1-hour cache write (default 4.0)")
    p.add_argument("--price-read", type=float, default=0.2, help="API-equivalent $ per Mtok, cache read (default 0.2)")
    return p


def main(argv=None):
    p = parser()
    args = p.parse_args(argv)
    if args.until and args.until <= args.since:
        p.error("--until must be after --since")
    if not os.path.isdir(os.path.expanduser(args.project)):
        p.error(f"--project is not a directory: {args.project}")
    try:
        ctx = Context(args)
    except (OSError, ValueError) as e:
        p.error(str(e))
    if not ctx.files:
        p.error("no *.jsonl files under --project")
    until = f", until {args.until}" if args.until else ""
    print(f"section {args.section}: {len(ctx.files)} files, since {args.since}{until}\n")
    SECTIONS[args.section](ctx)
    return 0


if __name__ == "__main__":
    sys.exit(main())
