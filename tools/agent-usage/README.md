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
| `dacc/claude`, `nerpa/claude`, `nerpa/qwen` | every field identical to the recorded results |
| `dacc/qwen` | sessions, prompts, tool-result bytes identical; one assistant turn (two shell-navigation calls) fewer than recorded — the archive was copied while a session was still writing |
| `AngaraBase/*` | not archived, so not reproducible; the live directories have grown since |

The analyzer itself is not the source of that difference: the original script and
this one return byte-identical JSON on the same archived directories.

## Categories

`read`, `search`, `shell-nav`, `dacc-access`, `dacc-ritual`, `cargo-diag`,
`git`, `shell-other`, `write`, `agent`, `web`, `other`. Shell subcategories are
coarse on purpose: the goal is the shape of the distribution, not exact
bookkeeping.

## Tests

```sh
python3 -m unittest discover tools/agent-usage
```

The tests run the script on small synthetic transcripts in both formats and check
the categories, the token arithmetic, the duplicate-record rule and the argument
handling. They are not part of the cargo gate, so the repository does not need
Python to be built or checked.
