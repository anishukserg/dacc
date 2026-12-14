# Security

## Reporting a vulnerability

Do not open an issue: it is public. Report privately through GitHub — the **Security**
tab → **Report a vulnerability**, or directly at
https://github.com/anishukserg/dacc/security/advisories/new.

Describe:

- which crate and which version or commit;
- what happens and why it is dangerous;
- how to reproduce it — a minimal example is best;
- a workaround you know, if there is one.

The maintainer confirms receipt and continues the discussion in the same private
message. The fix ships as an ordinary commit through the gate; the vulnerability
description is published after the fix.

## What is covered

- The `dacc-*` crates in this repository: the registry scan and the code it generates,
  the registration macros, the marker attribute, the work journal.
- `cargo dacc`: the git hooks and the gate, which run commands in a developer's
  repository.

Dependency vulnerabilities are checked by `cargo deny` in the gate and, against a fresh
advisory database, by `cargo dacc push-check` (from 1.2.0): every pushed tip passes it at the moment of
its own `push-check`, with the database of that moment (decisions 13 and 83). If a
dependency fix is already published, an ordinary issue is enough.

## Supported versions

DACC is a working draft. Fixes ship only in `master`; there are no separately
supported versions.
