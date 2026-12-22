# Agent usage analyzer

Measures where an agent's tokens go: per project and per client, the prompts,
assistant turns, tool calls, input / cached / output tokens, the peak context
and the tool-result bytes by category (file reads, search, shell navigation,
the dacc access layer, dacc rituals, cargo diagnostics, git, writes, ...).

It is the analyzer of the 2026-10-27/28 baseline (decisions 71 and 72, RFC-0004,
work `w-agent-baseline`). Its classification is that analyzer, unchanged: the
baseline and every later run stay comparable because it is the same analyzer.
Only the input and output paths became arguments.

## Run

```sh
python3 tools/agent-usage/analyze.py [--out results.json] NAME=KIND:DIRECTORY...
```

`KIND` is `qwen` or `claude`; `DIRECTORY` holds the session `*.jsonl` files (a
project may have several sources; Qwen `*.ledger.jsonl` files are skipped).
Where the clients keep them by default:

```sh
python3 tools/agent-usage/analyze.py --out results.json \
  dacc=qwen:$HOME/.qwen/projects/-home-dev-dacc/chats \
  dacc=claude:$HOME/.claude/projects/-home-dev-dacc
```

Only the standard library is used. The output is a readable summary on stdout
and, with `--out`, the aggregates as JSON. Transcripts never enter the
repository and the analyzer prints no transcript text, only counts.

## Reproducing the baseline

A baseline is reproduced from an **archived copy** of the session directories,
not from the live ones: sessions keep growing, and a resumed Claude Code session
copies old records into a new file (the `dup_uuid` counter exists for that), so
a time cut of the live directories does not return the old numbers. Copy the
session directories before a measured period starts and keep the copy outside
the repository.

What reproduces from the archive made on 2026-10-28:

| group | result |
|---|---|
| `dacc/claude`, `pilot-b/claude`, `pilot-b/qwen` | every field identical to the recorded results |
| `dacc/qwen` | sessions, prompts, tool-result bytes identical; one assistant turn (two shell-navigation calls) fewer than recorded — the archive was copied while a session was still writing |
| `pilot-a/*` | not archived, so not reproducible; the live directories have grown since |

The analyzer itself is not the source of that difference: the original script and
this one return byte-identical JSON on the same archived directories.

## Categories

`read`, `search`, `shell-nav`, `dacc-access`, `dacc-ritual`, `cargo-diag`,
`git`, `shell-other`, `write`, `agent`, `web`, `other`. Shell subcategories are
coarse on purpose: the goal is the shape of the distribution, not exact
bookkeeping.

## Turn measures

`turn_measures.py` is a second script beside the analyzer. `analyze.py` sums the
bytes of tool results by category per project; `turn_measures.py` counts what the
*next model request* pays: the cache read of a turn is attributed to the tools of
the step before it (split evenly among them), because that request carries their
results. One assistant message is one turn however many records it spans, and
`api-request-blob` records are skipped. It reads Claude Code transcripts only, and
its categories are finer (search by the kind of pattern, for one) and are not
`analyze.py`'s, so the two outputs are not compared number by number.

```sh
python3 tools/agent-usage/turn_measures.py SECTION --project DIR --since DATE \
    [--until DATE] [--allow settings.json]... [--hint NAME=REGEX]...
```

`DIR` holds the session `*.jsonl` files (`~/.claude/projects/<project>`, subagents
included); `--since` is inclusive and `--until` exclusive, so a re-run on growing
logs can be pinned to one cut. No path, project or command text is built in or
printed: the output is numbers and classes.

| section | what it counts |
|---|---|
| `turns` | cache read by the kind of the previous step; the share of turns that follow navigation only and their share of the read; navigation chains; search result sizes; re-read lines of `.rs`; by agent bucket (main, short and long subagent); calls per navigation turn |
| `targets` | the same attribution for reads and searches, by what they point at: project code, docs, logs and saved output, third-party code |
| `weeks` | by ISO week: for long subagents the navigation share of turns, calls and operations per navigation turn, KB per navigation turn; for all Bash calls the covered and uncovered chains and the heredoc, `$( )` and loop forms; the risky forms by class with the median wait for a result |
| `expiry` | cache rewrites after a pause (a turn that writes over `--rewrite-min` tokens and more than it reads) by what the step before did, with the tool wait against `--ttl`; subagent writes priced as 5-minute against 1-hour entries |
| `cargo` | cargo runs: verbs, filtered by a pipe, chained, redirected to a file, in the background; the cache read after them; their coverage by the rules |
| `runner` | runs of `test`, `nextest`, `check` and `clippy` by class: the runner (`cargo dacc run [--format X] <verb>`, known without a hint), a wrapper (`--hint 'build=REGEX'`, with the verb named in the line) or raw cargo; the share through the runner by verb and in all; the same runs chained or redirected to a file by hand; one-off scripts that name a test or the gate and repeats of the same command text (second and later time in one session: a main log with its subagents), each per 100 runs with both numbers. Then lines for what the parse of the `cargo` section does not see: see below. `fmt`, `build`, `doc`, `xtask` and `cargo dacc` without `run <verb>` are not counted. It measures only: no verdict |
| `batch` | consecutive navigation turns of long subagents whose next call names nothing from the previous step, so could have gone in the same message |

`--allow` is a settings file with `permissions.allow` (repeat it for project,
local and user files). `weeks` and `cargo` judge coverage by it as a prefix
estimate of the permission matcher; without it they say so and print the rest.
Prices (`--price-write-5m`, `--price-write-1h`, `--price-read`, dollars per Mtok)
and the lifetime `--ttl` are parameters with defaults; the output names the sums
as API-price equivalents, not spend. `--hint NAME=REGEX` adds a project's own
names (`ritual`, `git-read`, `build`, `script`, `docs`, `logs`) to the built-in
patterns: a project's read-only git wrapper counts as navigation only with
`--hint 'git-read=<wrapper regex>'`, otherwise it is a script and the navigation
share is lower. Commands are split by a quote-aware scanner: an operator, `<<` or
`$(` inside quotes does not count, and only the first command of a pipeline is
classified. A limit: `sed -i` is counted as a read, like the other forms of `sed`;
at pilot A that is 0.9% of the Bash calls since 2026-10-18.

The `runner` measures are taken by the parse of the `cargo` section (the same
`bare_text`, `operations`, `TO_FILE` and rule for scripts), so they stay comparable
with numbers counted that way. Its rules, to read the numbers by: one line is one
run, and the first run of the four verbs on it decides the verb and the class (a
second run on the same line is not seen); "chained", "to a file" and "wrapper" are
taken from the whole line, not from the run (`cargo clippy; cargo fmt > f` is a
run of clippy with its output in a file); a redirect `&>` does not count as a file
(`TO_FILE` is shared with `cargo`); a script is any line that names `*.sh` or `*.py`
and a test or gate and has no cargo run, so reading or committing such a file counts
too. After those measures come lines for the blind spots of that parse, each a
number and not part of the measures above:

- scripts among them run by their path or an interpreter: a line from the scripts
  above in which some part runs a `*.sh` or `*.py` by its path or through `python3`,
  `python`, `bash`, `sh`, `source` or `.`; the word of a test or the gate may stand in
  another part (`python3 -I t/x.py 2>&1 | grep test`). Reading or editing such a file
  is not it. The prefixes taken off before the path are `do`, `then`, `else`, `!`, `{`,
  `time`, `nohup`, `exec`, `command`, `timeout` with its flags and duration, `nice`
  with `-n N` and `env` with its flags and assignments; an interpreter's flags before
  the path are skipped, except `-c`, `-m` and a lone `-` (a cluster such as `-lc` too),
  which mean that the code is not in a file, so such a part is not a script by path;
- with `--hint`: wrapper calls with no verb in the line. A wrapper that itself calls
  the runner (a project's `tools/` command, for one) does not show a verb, so it is
  in no share above; this is its count;
- runs after a heredoc body: the scan stops at `<<`, so a run on a later line of such
  a command is not in the measures; the line cuts the bodies and counts those runs by
  class (a call counted here is not counted again as a wrapper call with no verb). The
  same cut serves the line of scripts run by their path and the line of refusals, so a
  script or a refused run after a body is seen there. A here-string `<<<` is not cut:
  the scan stops at it too, and a run after it is seen in no line;
- refused by a `PreToolUse` hook before running: a call whose result starts with
  `PreToolUse:` and holds `hook error` did not run, so it is in no measure above
  (not a run, not a script, not a repeat); the line counts the refused runs by class.

## Tests

```sh
python3 -m unittest discover tools/agent-usage
```

The tests run the script on small synthetic transcripts in both formats and check
the categories, the token arithmetic, the duplicate-record rule and the argument
handling; `test_turn_measures.py` does the same for `turn_measures.py`. They are
not part of the cargo gate, so the repository does not need Python to be built or
checked.

The `runner` section is held by the `Runner` tests: one synthetic transcript per
measure (class by verb and the forms of the runner, chain and file, scripts, repeats
within a session and across sessions, the subcommands that do not count) and by each
line of blind spots (heredoc bodies, scripts by path, wrapper without a verb, hook
refusals).
