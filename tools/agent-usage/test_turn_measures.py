"""Tests of the per-turn measures on small synthetic transcripts."""
import datetime as dt
import importlib.util
import json
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).with_name("turn_measures.py")

sys.dont_write_bytecode = True
_spec = importlib.util.spec_from_file_location("turn_measures", SCRIPT)
tm = importlib.util.module_from_spec(_spec)
sys.modules["turn_measures"] = tm
_spec.loader.exec_module(tm)

BASE = dt.datetime(2026, 10, 20, 10, 0, 0, tzinfo=dt.timezone.utc)  # a Tuesday, ISO week 43


def at(sec):
    return (BASE + dt.timedelta(seconds=sec)).strftime("%Y-%m-%dT%H:%M:%S.000Z")


def use(uid, name, **inp):
    return {"type": "tool_use", "id": uid, "name": name, "input": inp}


def assistant(mid, sec, cr, cw, blocks, split=False):
    """The records of one assistant message; split gives every block its own record."""
    usage = {"input_tokens": 1, "output_tokens": 5,
             "cache_read_input_tokens": cr, "cache_creation_input_tokens": cw}
    blocks = [{"type": "text", "text": "x"}] + list(blocks)
    groups = [[b] for b in blocks] if split else [blocks]
    return [
        {"type": "assistant", "timestamp": at(sec + i),
         "message": {"id": mid, "role": "assistant", "usage": usage, "content": g}}
        for i, g in enumerate(groups)
    ]


def tool_result(uid, sec, text="ok"):
    return {"type": "user", "timestamp": at(sec),
            "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": uid, "content": text}]}}


def session(steps, start=0, split=False):
    """steps: dicts with cr, cw, tools [(name, input[, result text])], gap; or {"compact": True}, {"blob": cr}.

    Every step is one assistant message followed by a result of each of its tools.
    """
    recs, sec, n = [], start, 0
    for i, st in enumerate(steps):
        if st.get("compact"):
            recs.append({"type": "user", "isCompactSummary": True, "timestamp": at(sec),
                         "message": {"role": "user", "content": "summary"}})
            sec += 1
            continue
        if "blob" in st:
            recs.append({"type": "api-request-blob", "timestamp": at(sec),
                         "message": {"role": "assistant", "id": f"blob{i}",
                                     "usage": {"cache_read_input_tokens": st["blob"]}, "content": []}})
            sec += 1
            continue
        blocks, uids = [], []
        texts = []
        for name, inp, *text in st.get("tools", []):
            n += 1
            blocks.append(use(f"u{i}-{n}", name, **inp))
            uids.append(f"u{i}-{n}")
            texts.append(text[0] if text else "ok")
        recs += assistant(f"m{i}", sec, st.get("cr", 0), st.get("cw", 0), blocks, split)
        sec += st.get("gap", 10)
        recs += [tool_result(u, sec, x) for u, x in zip(uids, texts)]
        sec += 1
    return recs


class Project:
    def __init__(self, case):
        self.dir = Path(tempfile.mkdtemp())
        case.addCleanup(shutil.rmtree, self.dir, ignore_errors=True)

    def write(self, rel, records):
        path = self.dir / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("\n".join(json.dumps(r) for r in records) + "\n", encoding="utf-8")
        return path

    def allow(self, *rules, name="settings.json"):
        path = self.dir.parent / f"{self.dir.name}-{name}"
        path.write_text(json.dumps({"permissions": {"allow": [f"Bash({r})" for r in rules]}}), encoding="utf-8")
        return str(path)


def run(section, project, *extra, since="2026-10-01"):
    return subprocess.run(
        [sys.executable, "-I", str(SCRIPT), section, "--project", str(project.dir), "--since", since, *extra],
        capture_output=True, text=True,
    )


def ok(case, section, project, *extra, **kw):
    r = run(section, project, *extra, **kw)
    case.assertEqual(r.returncode, 0, r.stderr)
    return r.stdout


def shares(out):
    """category -> (percent, calls) from the cache-read table of the turns section"""
    return {m.group(2).strip(): (float(m.group(1)), int(m.group(3)))
            for m in re.finditer(r"^\s*(\d+\.\d)%\s+(.+?)\s+calls\s+(\d+)", out, re.M)}


def classify(cmd, **kw):
    return tm.classify("Bash", {"command": cmd}, "", **kw)[0]


class Attribution(unittest.TestCase):
    def test_cache_read_goes_to_the_tools_of_the_previous_step(self):
        p = Project(self)
        p.write("s.jsonl", session([
            {"cr": 100, "tools": [("Read", {"file_path": "a.rs"})]},
            {"cr": 1000, "tools": [("Bash", {"command": "cargo test"})]},
            {"cr": 10000},
        ]))
        out = ok(self, "turns", p)
        self.assertIn("turns 3, cache read 11100 tokens", out)
        s = shares(out)
        self.assertEqual(s["after a prompt or text"][0], 0.9)
        self.assertEqual(s["read .rs"][0], 9.0)
        self.assertEqual(s["build, test, lint"][0], 90.1)

    def test_the_read_is_split_between_the_tools_of_a_step(self):
        p = Project(self)
        p.write("s.jsonl", session([
            {"tools": [("Read", {"file_path": "a.rs"}), ("Bash", {"command": "ls"})]},
            {"cr": 1000},
        ]))
        s = shares(ok(self, "turns", p))
        self.assertEqual(s["read .rs"][0], 50.0)
        self.assertEqual(s["list files"][0], 50.0)

    def test_a_compaction_breaks_the_attribution(self):
        p = Project(self)
        p.write("s.jsonl", session([
            {"tools": [("Read", {"file_path": "a.rs"})]},
            {"compact": True},
            {"cr": 1000},
        ]))
        s = shares(ok(self, "turns", p))
        self.assertEqual(s["after a prompt or text"][0], 100.0)
        self.assertNotIn("read .rs", s)

    def test_turns_after_navigation_only(self):
        p = Project(self)
        p.write("s.jsonl", session([
            {"tools": [("Read", {"file_path": "a.rs"})]},
            {"cr": 300, "tools": [("Read", {"file_path": "b.rs"})]},
            {"cr": 700, "tools": [("Bash", {"command": "cargo test"})]},
            {"cr": 3000},
        ]))
        out = ok(self, "turns", p)
        self.assertIn("turns that follow navigation only: 50.0% of turns, 25.0% of cache read", out)


class Records(unittest.TestCase):
    def test_api_request_blob_records_are_skipped(self):
        p = Project(self)
        p.write("s.jsonl", session([{"cr": 100}, {"blob": 999999}, {"cr": 1000}]))
        out = ok(self, "turns", p)
        self.assertIn("turns 2, cache read 1100 tokens", out)

    def test_one_message_in_several_records_is_one_turn(self):
        p = Project(self)
        p.write("s.jsonl", session([
            {"cr": 500, "tools": [("Read", {"file_path": "a.rs"}), ("Bash", {"command": "ls"})]},
            {"cr": 900},
        ], split=True))
        out = ok(self, "turns", p)
        self.assertIn("turns 2, cache read 1400 tokens", out)
        s = shares(out)
        self.assertEqual(s["read .rs"], (32.1, 1))     # half of 900 of 1400
        self.assertEqual(s["list files"], (32.1, 1))

    def test_a_tool_use_copied_into_another_record_is_counted_once(self):
        p = Project(self)
        recs = session([{"cr": 10, "tools": [("Read", {"file_path": "a.rs"})]}, {"cr": 20}])
        recs.insert(1, dict(recs[0]))        # the same record twice
        p.write("s.jsonl", recs)
        self.assertEqual(shares(ok(self, "turns", p))["read .rs"][1], 1)

    def test_until_closes_the_period(self):
        p = Project(self)
        p.write("s.jsonl", session([{"cr": 100}, {"cr": 200}]))
        p.write("t.jsonl", session([{"cr": 5000}], start=3 * 24 * 3600))
        self.assertIn("turns 3, cache read 5300 tokens", ok(self, "turns", p))
        self.assertIn("turns 2, cache read 300 tokens", ok(self, "turns", p, "--until", "2026-10-21"))
        self.assertIn("turns 0", ok(self, "turns", p, since="2026-10-24"))


class SearchParsing(unittest.TestCase):
    def test_alternatives_in_quotes_stay_in_the_pattern(self):
        self.assertEqual(classify('rg "foo|bar|baz" src'), "search: several identifiers")
        self.assertEqual(classify("rg 'foo|bar' src | head -5"), "search: several identifiers")
        self.assertEqual(classify('grep -n "foo\\|bar" f.rs'), "search: several identifiers")
        self.assertEqual(tm.classify("Grep", {"pattern": "foo|bar"}, "")[0], "search: several identifiers")

    def test_separators_inside_quotes_do_not_cut_a_search(self):
        self.assertEqual(classify('grep -n "fn a\\|let b;" f.rs'), "search: definition")
        self.assertEqual(classify('rg "a && b" src'), "search: text or regex")
        self.assertEqual(classify('grep -n "^<<<<<<<" crates/x.rs'), "search: text or regex")

    def test_what_follows_a_pipe_is_not_parsed(self):
        self.assertEqual(classify("rg Foo src | awk '{print $1'"), "search: one identifier")
        self.assertEqual(classify("rg Foo src | head; echo 'unbalanced"), "search: one identifier")

    def test_a_comment_with_an_apostrophe_does_not_swallow_the_command(self):
        self.assertEqual(tm.first_command("# don't stop\nrg foo src"), "rg foo src")

    def test_pattern_kinds(self):
        self.assertEqual(tm.kind_of_pattern("fn parse"), "def")
        self.assertEqual(tm.kind_of_pattern("Foo::bar"), "ident")
        self.assertEqual(tm.kind_of_pattern(r"foo\|bar"), "idents")
        self.assertEqual(tm.kind_of_pattern("a.*b"), "text")


class Shell(unittest.TestCase):
    def test_operators_in_quotes_do_not_split(self):
        self.assertEqual(tm.scan('echo "a && b"; ls').parts, (("", 'echo "a && b"'), (";", "ls")))
        self.assertEqual(tm.scan("rg 'a|b' x | head").parts, (("", "rg 'a|b' x"), ("|", "head")))
        self.assertEqual(len(tm.scan(r'grep "a\"b|c" f | head').parts), 2)

    def test_heredoc_and_substitution_only_outside_quotes(self):
        self.assertFalse(tm.scan('grep "<<<<" f').heredoc)
        self.assertTrue(tm.scan("cat <<EOF\nx\nEOF").heredoc)
        self.assertEqual(tm.scan("cat <<EOF\nx\nEOF").parts, (("", "cat"),))
        self.assertTrue(tm.scan("git commit -m \"$(cat <<'EOF'\nmsg\nEOF\n)\"").heredoc)
        self.assertFalse(tm.scan("echo '$(x) `y`'").subst)
        self.assertTrue(tm.scan('echo "$(x)"').subst)
        self.assertTrue(tm.scan("echo `x`").subst)

    def test_shapes(self):
        self.assertEqual(tm.shape_of("ls")[0], "single")
        self.assertEqual(tm.shape_of("ls | wc -l")[0], "chain")
        self.assertEqual(tm.shape_of("rg 'a|b' x")[0], "single")
        self.assertEqual(tm.shape_of("for f in a b; do echo $f; done")[0], "loop")
        self.assertEqual(tm.shape_of("echo $(date)")[0], "substitution")
        self.assertEqual(tm.shape_of("python3 - <<'PY'\nprint(1)\nPY")[0], "heredoc")

    def test_operations_count_pipe_stages_once(self):
        self.assertEqual(tm.operations("rg x | head"), 1)
        self.assertEqual(tm.operations('cd d && rg "a;b" y | head; ls'), 3)
        self.assertEqual(tm.operations("a\nb"), 2)

    def test_hints_extend_the_built_in_patterns(self):
        pats = tm.Patterns(["ritual=my-commit", "build=my-wrapper", "git-read=my-git-ro"])
        self.assertEqual(classify("./my-commit.sh -m x", pats=pats), "ritual (commit, ledger, merge)")
        self.assertEqual(classify("my-wrapper.sh test", pats=pats), "build, test, lint")
        self.assertEqual(classify("my-git-ro.sh log", pats=pats), "git read")
        self.assertEqual(classify("./my-commit.sh -m x"), "script")
        with self.assertRaises(ValueError):
            tm.Patterns(["nope=x"])


class Coverage(unittest.TestCase):
    def setUp(self):
        self.p = Project(self)
        self.allow = self.p.allow("rg:*", "head:*", "cargo test:*", "make all", "git status *")

    def rules(self):
        return tm.Allow([self.allow])

    def test_rules(self):
        a = self.rules()
        self.assertTrue(a.covers("rg foo src"))
        self.assertTrue(a.covers("FOO=1 rg foo"))
        self.assertTrue(a.covers("make all"))
        self.assertFalse(a.covers("make all now"))
        self.assertTrue(a.covers("git status -s"))
        self.assertFalse(a.covers("wc -l"))
        self.assertFalse(a.covers("rgrep x"))

    def test_covered_and_uncovered_chains_and_heredocs(self):
        calls = [
            "rg foo src | head -5",
            "rg foo src | wc -l",
            "python3 - <<'PY'\nprint(1)\nPY",
            "rg 'a|b' src",
        ]
        self.p.write("s.jsonl", session([{"tools": [("Bash", {"command": c}) for c in calls]}]))
        out = ok(self, "weeks", self.p, "--allow", self.allow, "--min-week", "1")
        self.assertRegex(out, r"(?m)^2026-W43\s+4\s+25%\s+25\.0%\s+25\.0%")
        self.assertRegex(out, r"(?m)^\s+1\s+\S+\s+chain with an uncovered part\s+other")
        self.assertRegex(out, r"(?m)^\s+1\s+\S+\s+heredoc\s+python")
        self.assertIn("read or filter 100%", out)

    def test_without_rules_the_sections_that_need_them_say_so(self):
        self.p.write("s.jsonl", session([{"tools": [("Bash", {"command": "cargo test"}),
                                                   ("Bash", {"command": "cat <<EOF\nx\nEOF"})]}]))
        weeks = ok(self, "weeks", self.p, "--min-week", "1")
        cargo = ok(self, "cargo", self.p)
        self.assertIn("needs --allow", weeks)
        self.assertIn("needs --allow", cargo)
        self.assertRegex(weeks, r"(?m)^2026-W43\s+2\s+50\.0%")        # the heredoc needs no rules
        self.assertNotIn("covered 1", cargo)

    def test_a_missing_settings_file_is_a_usage_error(self):
        self.p.write("s.jsonl", session([{"cr": 1}]))
        r = run("weeks", self.p, "--allow", str(self.p.dir / "nope.json"))
        self.assertEqual(r.returncode, 2)
        self.assertNotIn("Traceback", r.stderr)


class Expiry(unittest.TestCase):
    def test_rewrites_after_a_pause_by_what_the_step_before_did(self):
        p = Project(self)
        p.write("s.jsonl", session([
            {"cw": 20000, "tools": [("Bash", {"command": "cargo test"})]},   # first turn: no pause before it
            {"cw": 50000, "cr": 1000, "tools": [("Read", {"file_path": "a.rs"})]},    # a rewrite after a build
            {"cw": 50000, "cr": 60000},      # writes less than it reads: not a rewrite
            {"cw": 40000, "cr": 0},          # a rewrite after a step without tools
            {"cw": 100, "cr": 0},            # small
        ]))
        out = ok(self, "expiry", p)
        self.assertRegex(out, r"(?m)^2 events, 0\.1 Mtok written")
        self.assertRegex(out, r"(?m)build, test, lint\s+events\s+1\b")
        self.assertRegex(out, r"(?m)no tool: prompt or model pause\s+events\s+1\b")
        self.assertNotIn("trivial tools only", out)

    def test_a_rewrite_after_a_compaction_is_marked(self):
        p = Project(self)
        p.write("s.jsonl", session([{"cw": 1}, {"compact": True}, {"cw": 90000}]))
        out = ok(self, "expiry", p)
        self.assertIn("1 events", out)
        self.assertIn("of the events 1 (0.1 Mtok) come right after a compaction marker", out)

    def test_wait_beyond_the_lifetime_and_the_price_parameters(self):
        p = Project(self)
        p.write("sess/subagents/agent-1.jsonl", session([
            {"cw": 2_000_000, "tools": [("Bash", {"command": "sleep 400"})], "gap": 400},
            {"cw": 2_000_000},
        ]))
        out = ok(self, "expiry", p, "--price-write-5m", "1", "--price-write-1h", "2", "--price-read", "0.5")
        self.assertIn("API prices (an equivalent in dollars, not spend)", out)
        self.assertRegex(out, r"script, ritual or other shell\s+events\s+1\s+median tool wait\s+\d+s\s+tool wait >= 300 s: 1")
        self.assertRegex(out, r"short turns\s+2\s+write Mtok base\s+2\.0 rewrite\s+2\.0\s+now \$\s+4\s+with 1h \$\s+5\s+change\s+\+1")
        out = ok(self, "expiry", p, "--ttl", "500")
        self.assertIn("tool wait >= 500 s: 0", out)
        self.assertIn("5-minute write $2.5/Mtok, 1-hour write $4.0/Mtok, read $0.2/Mtok", out)


class Cargo(unittest.TestCase):
    def test_runs_and_how_they_were_made(self):
        p = Project(self)
        calls = [
            "cargo nextest run -p x 2>&1 | tail -20",
            "cargo test > out.log",
            'rg "cargo test" docs',
            "bash -c 'cargo check -p y'",
            "cd x && cargo fmt",
        ]
        p.write("s.jsonl", session([{"cr": 5, "tools": [("Bash", {"command": c}) for c in calls]}, {"cr": 95}]))
        allow = p.allow("cargo nextest:*", "tail:*", "cargo test:*", "cargo fmt:*", "cd:*")
        out = ok(self, "cargo", p, "--allow", allow)
        self.assertIn("cargo runs: 4", out)
        self.assertIn("nextest: 1 (25%)", out)
        self.assertIn("output filtered by a pipe: 1 (25%)", out)
        self.assertIn("chained with && || ; or a newline: 1 (25%)", out)       # a pipe is not a chain; cd && is
        self.assertIn("output redirected to a file: 1 (25%)", out)             # 2>&1 is not a file
        self.assertIn("covered 3, single command, not covered 1", out)
        self.assertIn("cache read after turns that ran cargo: 95.0%", out)


class Runner(unittest.TestCase):
    def bash(self, *calls, rel="s.jsonl", p=None):
        """calls: a command, or (command, text of its result)"""
        p = p or Project(self)
        tools = [("Bash", {"command": c}) if isinstance(c, str) else ("Bash", {"command": c[0]}, c[1]) for c in calls]
        p.write(rel, session([{"cr": 5, "tools": tools}, {"cr": 95}]))
        return p

    def test_share_through_the_runner_by_verb(self):
        p = self.bash(
            "cargo dacc run test -p x", "cargo dacc run nextest", "cargo dacc run clippy --workspace",
            "cargo test", "cargo +nightly clippy", "run.sh slot HEAD -- cargo nextest run",
            "cargo fmt", "cargo build", "cargo dacc run build", "cargo dacc run doc", "cargo xtask x",
            "cargo dacc status", 'rg "cargo test" docs',          # not runs of the four verbs
        )
        out = ok(self, "runner", p, "--hint", r"build=run\.sh")
        self.assertIn("runs of test, nextest, check, clippy: 6", out)
        self.assertIn("  test: 1 of 2 = 50%  (wrapper 0, raw cargo 1)", out)
        self.assertIn("  nextest: 1 of 2 = 50%  (wrapper 1, raw cargo 0)", out)
        self.assertIn("  check: 0 of 0 = 0%  (wrapper 0, raw cargo 0)", out)
        self.assertIn("  clippy: 1 of 2 = 50%  (wrapper 0, raw cargo 1)", out)
        self.assertIn("  all: 3 of 6 = 50%  (wrapper 1, raw cargo 2)", out)
        self.assertNotIn("needs --hint", out)

    def test_without_a_hint_a_wrapper_is_raw_cargo(self):
        p = self.bash("cargo dacc run check", "run.sh slot HEAD -- cargo nextest run")
        out = ok(self, "runner", p)
        self.assertIn("  all: 1 of 2 = 50%  (wrapper 0, raw cargo 1)", out)
        self.assertIn("wrapper: none counted, needs --hint 'build=REGEX'", out)
        self.assertNotIn("wrapper calls with no verb", out)

    def test_forms_of_the_runner_the_cli_takes(self):
        p = self.bash("cargo dacc run --format json test", "cargo +nightly dacc run clippy",
                      "cargo +nightly dacc run --format text nextest", "cargo dacc run --format=json check",
                      "cargo dacc run --format json build")
        out = ok(self, "runner", p)
        self.assertIn("runs of test, nextest, check, clippy: 3", out)      # --format=X is not taken by the parse
        self.assertIn("  all: 3 of 3 = 100%", out)

    def test_chains_and_output_to_a_file(self):
        p = self.bash(
            "cd x && cargo dacc run test",                  # chained, runner
            "cargo test > out.log",                         # file, raw
            "cargo nextest run 2>&1 | tail -5",             # neither: a pipe is not a chain, 2>&1 is not a file
            "cargo dacc run check | tee check.log",         # file by tee, runner
            "cargo clippy; cargo fmt > fmt.log",            # chained, file: taken from the whole line, not from the run
            "cargo fmt && cargo build",                     # not a run of the four verbs
        )
        out = ok(self, "runner", p)
        self.assertIn("runs of test, nextest, check, clippy: 5", out)
        self.assertIn("chained with && || ; or a newline: 2 of 5 = 40%  (runner 1 of 2, wrapper 0 of 0, raw cargo 1 of 3)", out)
        self.assertIn("output redirected to a file by hand: 3 of 5 = 60%  (runner 1 of 2, wrapper 0 of 0, raw cargo 2 of 3)", out)

    def test_one_off_scripts_per_hundred_runs(self):
        p = self.bash(
            "./tools/gate.sh", "python3 tests.py", "bash cleanup.sh",     # the first two name a test or the gate
            "./gate.sh && cargo test",                                   # a run, not a script
            "./gate.sh && cargo fmt",                                    # has a cargo run of the cargo section, not a script
            "run.sh slot HEAD -- tools/agent/test",                      # a wrapper without a verb, not a script
            "cargo dacc run nextest", "cargo dacc run clippy", "cargo test", "cargo check",
        )
        out = ok(self, "runner", p, "--hint", r"build=run\.sh")
        self.assertIn("one-off scripts that name a test or gate: 2 of 5 runs = 40.0 per 100 runs", out)
        self.assertIn("wrapper calls with no verb in the line: 1", out)

    def test_scripts_run_by_path_or_interpreter(self):
        p = self.bash(
            "grep -n cargo x.py", "sed -n 1p tests/run.sh", "cargo dacc commit -F m -- tools/gate.sh",   # only name one
            "./tools/gate.sh", "python3 tests.py", "bash t/run-tests.sh", "cd x && ./t/gate.sh",       # run one
            "python3 -I t/test.py", "timeout 600 ./gate.sh", "time bash -x tests/run.sh",              # flags, prefixes
            "source tests/env.sh", ". ./gate.sh", "for f in a b; do ./tests/run.sh; done",            # source, a loop body
            "python3 -I t/x.py 2>&1 | grep test",                                                       # the word is in another part
            "python3 -c 'x' tests/a.py", "python3 -m pytest tests/t.py", "bash - < tests/run.sh",     # code, not a file
            "cargo dacc run test",
        )
        out = ok(self, "runner", p)
        self.assertIn("one-off scripts that name a test or gate: 17 of 1 runs = 1700.0 per 100 runs", out)
        self.assertIn("scripts among them run by their path or an interpreter: 11 of 1 runs = 1100.0 per 100 runs", out)

    def test_prefixes_and_flags_before_a_script(self):
        for cmd, yes in (
            ("timeout -s KILL 60 ./gate.sh", True), ("nice -n 5 ./gate.sh", True), ("nohup ./gate.sh", True),
            ("env -u A B=1 python3 -u tests.py", True), ("FOO=1 command bash gate.sh", True),
            ("if true; then ./gate.sh; fi", True), ("bash -lc gate.sh", False), ("env A=1 cargo x", False),
        ):
            self.assertEqual(tm.launched_script(cmd), yes, cmd)

    def test_repeats_count_in_a_session_with_its_subagents(self):
        p = self.bash("cargo dacc run test", " cargo dacc run test ", "cargo dacc run  test", "cargo dacc run test",
                      "cargo fmt", "cargo fmt", "cargo dacc run build", "cargo dacc run build", rel="a.jsonl")
        self.bash("cargo dacc run test", "cargo dacc run check", rel="a/subagents/agent-1.jsonl", p=p)   # same session
        self.bash("cargo dacc run test", "cargo dacc run check", rel="b/subagents/agent-1.jsonl", p=p)   # another session
        self.bash("cargo dacc run check", rel="b.jsonl", p=p)
        out = ok(self, "runner", p)
        # session a: the main log repeats its first test twice (the third text differs by a space inside) and its
        # subagent repeats it once more: 3; session b: the subagent's check is repeated by the main log: 1
        self.assertIn("repeats of the same command in one session (a main log with its subagents): 4 of 9 runs", out)

    def test_nothing_to_count_and_no_command_text(self):
        mark = "zq7mark"
        p = self.bash(f"cargo fmt # {mark}", f"echo {mark}")
        out = ok(self, "runner", p)
        self.assertIn("runs of test, nextest, check, clippy: 0", out)
        self.assertIn("  all: 0 of 0 = 0%", out)
        self.assertIn("in one session (a main log with its subagents): 0 of 0 runs = 0.0 per 100 runs", out)
        self.assertNotIn(mark, out)

    def test_runs_after_the_body_of_a_heredoc(self):
        p = self.bash(
            "cat > m <<'EOF'\nmsg\nEOF\ncargo dacc run test",            # runner after a body
            "git commit -F - <<EOF\nmsg\nEOF\ncd x\ncargo test",         # raw after a body
            "cat <<-X <<'Y'\n\tx\n\tX\ny\nY\ncargo dacc run check",   # two bodies, tabs
            "cat > m <<'EOF'\nmsg cargo test\nEOF",                       # a heredoc, nothing after it
            "cargo dacc run clippy <<'EOF'\nbody\nEOF",                   # before the body: in the measures
            "echo 'a <<E' && cargo nextest run",                           # a quoted << is no heredoc: in the measures
            "echo '<<EOF' && cat <<E\nb\nE\ncargo check",                  # a quoted << before a real one: not its marker
        )
        out = ok(self, "runner", p)
        self.assertIn("runs of test, nextest, check, clippy: 2", out)
        self.assertIn("  runs after a heredoc body: 4 (runner 2, wrapper 0, raw cargo 2)", out)

    def test_a_script_after_a_heredoc_body_is_run_by_its_path(self):
        p = self.bash("cat > gate.sh <<'EOF'\nx\nEOF\n./gate.sh", "cat > gate.sh <<'EOF'\nx\nEOF", "cargo dacc run test")
        out = ok(self, "runner", p)
        self.assertIn("one-off scripts that name a test or gate: 2 of 1 runs = 200.0 per 100 runs", out)
        self.assertIn("scripts among them run by their path or an interpreter: 1 of 1 runs = 100.0 per 100 runs", out)

    def test_a_wrapper_before_a_heredoc_with_a_run_after_it_is_counted_once(self):
        p = self.bash("run.sh <<EOF\nx\nEOF\ncargo test", "run.sh slot")
        out = ok(self, "runner", p, "--hint", r"build=run\.sh")
        self.assertIn("wrapper calls with no verb in the line: 1", out)                    # only the second
        self.assertIn("runs after a heredoc body: 1 (runner 0, wrapper 1, raw cargo 0)", out)

    def test_calls_refused_by_a_hook_did_not_run(self):
        refusal = "PreToolUse:Bash hook error: [x]: use the runner"
        p = self.bash(("cargo test", refusal), ("cargo dacc run clippy", refusal), ("./gate.sh", refusal),
                      ("cat <<EOF\nx\nEOF\ncargo check", refusal),                 # refused after a heredoc body
                      "cargo dacc run test", ("cargo test", "error: the output mentions PreToolUse: hook error"))
        out = ok(self, "runner", p)
        self.assertIn("runs of test, nextest, check, clippy: 2", out)
        self.assertIn("  test: 1 of 2 = 50%  (wrapper 0, raw cargo 1)", out)           # the second raw test ran
        self.assertIn("  refused by a PreToolUse hook before running: 3 (runner 1, wrapper 0, raw cargo 2)", out)
        self.assertIn("one-off scripts that name a test or gate: 0 of 2 runs", out)


class Targets(unittest.TestCase):
    def test_reads_and_searches_by_what_they_point_at(self):
        p = Project(self)
        p.write("s.jsonl", session([
            {"tools": [("Read", {"file_path": "crates/a/src/lib.rs"})]},
            {"cr": 1000, "tools": [("Grep", {"pattern": "x", "path": "docs/"})]},
            {"cr": 3000},
        ]))
        out = ok(self, "targets", p)
        self.assertRegex(out, r"(?m)^\s*75\.0%\s+search\s+docs and registers")
        self.assertRegex(out, r"(?m)^\s*25\.0%\s+read\s+project code")
        out = ok(self, "targets", p, "--hint", "docs=nothing-matches-this")
        self.assertRegex(out, r"(?m)^\s*75\.0%\s+search\s+docs and registers")      # docs/ is built in


class Batch(unittest.TestCase):
    def test_pairs_of_navigation_turns_that_could_share_a_message(self):
        p = Project(self)
        steps = [
            {"tools": [("Read", {"file_path": "a.rs"})]},
            {"cr": 100, "tools": [("Read", {"file_path": "b.rs"})]},       # names nothing from the step before
            {"cr": 300, "tools": [("Read", {"file_path": "b.rs"})]},       # names b.rs, which the step before read
        ] + [{} for _ in range(97)]
        p.write("s/subagents/agent-1.jsonl", session(steps))
        out = ok(self, "batch", p)
        self.assertIn("navigation turns 3", out)
        self.assertIn("consecutive navigation pairs 2", out)
        self.assertIn("1 = 50% of pairs", out)
        self.assertIn("cache read of those turns: 25.0% of long-subagent cache read", out)


class Weeks(unittest.TestCase):
    def test_navigation_turns_of_long_subagents(self):
        p = Project(self)
        steps = [
            {"tools": [("Read", {"file_path": "a.rs"})]},
            {"tools": [("Bash", {"command": "rg x src && rg y src"}), ("Read", {"file_path": "b.rs"})]},
            {"tools": [("Bash", {"command": "cargo test"})]},
        ] + [{} for _ in range(97)]
        p.write("s/subagents/agent-1.jsonl", session(steps))
        out = ok(self, "weeks", p, "--min-week", "1")
        # 2 of 100 turns are navigation; 3 calls over 2 turns, 4 operations over 2 turns
        self.assertRegex(out, r"(?m)^2026-W43\s+100\s+2%\s+1\.50\s+2\.00\s")


class Arguments(unittest.TestCase):
    def test_marker_text_of_the_transcripts_is_never_printed(self):
        p = Project(self)
        mark = "SECRETMARK"
        p.write("s.jsonl", session([
            {"cr": 10, "tools": [("Bash", {"command": f"cargo test -p {mark} | head"}),
                                 ("Read", {"file_path": f"/x/{mark}/a.rs"}),
                                 ("Grep", {"pattern": f"{mark}_fn", "path": f"{mark}/docs"}),
                                 ("Bash", {"command": f"python3 - <<'PY'\nprint('{mark}')\nPY"})]},
            {"cr": 50000, "cw": 90000},
        ]))
        p.write("s/subagents/a.jsonl", session([{"tools": [("Bash", {"command": f"rg {mark} src; ls"})]}] * 3))
        allow = p.allow("rg:*")
        for section in tm.SECTIONS:
            r = run(section, p, "--allow", allow, "--min-week", "1")
            self.assertEqual(r.returncode, 0, r.stderr)
            self.assertNotIn(mark, r.stdout + r.stderr, section)

    def test_usage_errors(self):
        p = Project(self)
        p.write("s.jsonl", session([{"cr": 1}]))
        empty = Project(self)
        for args in (
            ["turns", "--since", "2026-10-01"],                                         # no --project
            ["turns", "--project", str(p.dir)],                                         # no --since
            ["turns", "--project", str(p.dir / "nope"), "--since", "2026-10-01"],
            ["turns", "--project", str(empty.dir), "--since", "2026-10-01"],            # no transcripts
            ["turns", "--project", str(p.dir), "--since", "yesterday"],
            ["turns", "--project", str(p.dir), "--since", "2026-10-05", "--until", "2026-10-01"],
            ["turns", "--project", str(p.dir), "--since", "2026-10-01", "--hint", "bogus=x"],
            ["nonsense", "--project", str(p.dir), "--since", "2026-10-01"],
        ):
            r = subprocess.run([sys.executable, "-I", str(SCRIPT), *args], capture_output=True, text=True)
            self.assertEqual(r.returncode, 2, args)
            self.assertNotIn("Traceback", r.stderr, args)


if __name__ == "__main__":
    unittest.main()
