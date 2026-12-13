"""Общее четырёх команд tools/agent: корень, лог, запуск, обрезка ответа.

Контракт команд — у владельца портфеля (D-006.4): первая строка — вердикт,
последняя — `LOG: <путь>`, весь ответ не больше 8 КБ, код возврата 0 только
при OK. Проверок здесь нет: команды зовут cargo dacc и cargo.
"""

import json
import os
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
TARGET = Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target")
LOG_DIR = TARGET / "agent"
BUDGET = 8000
KEEP = 20


def new_log(verb):
    """Путь нового лога команды; старше двадцати последних — удаляются."""
    LOG_DIR.mkdir(parents=True, exist_ok=True)
    old = sorted(LOG_DIR.glob(f"{verb}-*.log"))
    for stale in old[: max(0, len(old) - KEEP + 1)]:
        stale.unlink(missing_ok=True)
    return LOG_DIR / f"{verb}-{int(time.time() * 1000)}-{os.getpid()}.log"


def tool(prebuilt=False):
    """Команда инструмента. `prebuilt` — собранный бинарь дерева, если он есть:
    `run` не зависит от правок дерева, а пересборка cargo-dacc съела бы
    минуту check. Иначе — алиас `cargo dacc` из .cargo/config.toml."""
    binary = TARGET / "debug" / "cargo-dacc"
    if prebuilt and binary.is_file():
        return [str(binary), "dacc"]
    return ["cargo", "dacc"]


def run(argv, log, env=None):
    """Запуск без оболочки из корня; stdout и stderr дописываются в лог.
    Возвращает код и stdout отдельно (stderr остаётся только в логе)."""
    with open(log, "a", encoding="utf-8") as sink:
        sink.write(f"$ {' '.join(argv)}\n")
        sink.flush()
        done = subprocess.run(
            argv,
            cwd=ROOT,
            stdout=subprocess.PIPE,
            stderr=sink,
            text=True,
            env={**os.environ, **(env or {})},
        )
        sink.write(done.stdout)
        sink.write(f"\n[exit {done.returncode}]\n\n")
    return done.returncode, done.stdout


def outcome(stdout):
    """Последняя строка JSON-ответа cargo dacc (`dacc-outcome`) или None."""
    for line in reversed(stdout.splitlines()):
        line = line.strip()
        if line.startswith("{"):
            try:
                return json.loads(line)
            except json.JSONDecodeError:
                return None
    return None


def digest_lines(digest):
    """Провалы digest: ошибка — место, код и первая строка; тест — имя и место."""
    lines = []
    for error in (digest or {}).get("messages", {}).get("errors", []):
        place = error.get("file") or "?"
        if error.get("line"):
            place += f":{error['line']}"
        code = f" {error['code']}" if error.get("code") else ""
        lines.append(f"{place}{code} {error.get('head', '')}".rstrip())
    for test in (digest or {}).get("failed", []):
        detail = (test.get("detail") or "").splitlines()
        tail = f" — {detail[0]}" if detail else ""
        lines.append(f"{test.get('name', '?')} at {test.get('place') or '?'}{tail}")
    return lines


def noise(line):
    """Строка, которая агенту ничего не говорит: предупреждение cargo об
    алиасе dacc поверх установленной команды и его примечания."""
    text = line.strip()
    return (
        "user-defined alias `dacc` is shadowing" in text
        or text == "|"
        or text.startswith("= note: this was previously accepted")
    )


def answer(verdict, lines, log, ok, code=1):
    """Печатает ответ в пределах 8 КБ и выходит: 0 только при OK, иначе
    `code` (2 — неверный вызов)."""
    tail = f"LOG: {log}"
    out = [verdict]
    used = len(verdict.encode()) + len(tail.encode()) + 2
    seen = set()
    lines = [l for l in lines if not noise(l) and not (l in seen or seen.add(l))]
    for index, line in enumerate(lines):
        size = len(line.encode()) + 1
        if used + size > BUDGET - 80:
            out.append(f"… shown {index} of {len(lines)}; the rest is in the log")
            break
        out.append(line)
        used += size
    out.append(tail)
    print("\n".join(out))
    sys.exit(0 if ok else code)
