//! Срок заявки исполняет калитка (работа w-intake-ttl, решение 65): открытая
//! заявка с истёкшим сроком — отказ `intake-expired`; срок судится по дате
//! коммита, а не по часам, поэтому вердикт повторяем. Продление срока —
//! ручка ослабления храповика; `status` показывает заявки у предела.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 9 мест на 2026-12-15")]

use crate::common;

use common::{clean, Run, TempRepo};

const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";

const OPEN: &str = "IntakeOutcome::Open";

/// Запись заявки `id` вида `kind`, открытой 2026-09-01, со сроком в `day`
/// октября 2026.
fn intake_of(id: &str, day: u32, kind: &str, outcome: &str) -> String {
    format!(
        "dacc_work::intake!(\"{id}\",\n    title: NonEmptyStr::new(\"Нужен экспорт\"),\n    kind: IntakeKind::{kind},\n    source: NonEmptyStr::new(\"пилот\"),\n    owner: crate::admission::a_maintainer,\n    opened: date!(2026, 9, 1),\n    due: dacc_core::date!(2026, 10, {day}),\n    outcome: {outcome},\n);\n"
    )
}

/// Запись заявки вида Request.
fn intake(id: &str, day: u32, outcome: &str) -> String {
    intake_of(id, day, "Request", outcome)
}

/// Коммит всего дерева с заданной датой коммитера: от неё зависит вердикт.
fn commit_at(repo: &TempRepo, date: &str, subject: &str) {
    repo.git(&["add", "-A"]);
    let output = clean("git")
        .current_dir(&repo.root)
        .env("GIT_COMMITTER_DATE", format!("{date}T12:00:00+0000"))
        .args(["commit", "-q", "--no-verify", "-m", subject])
        .output()
        .expect("git не запустился");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Репозиторий с заявкой, закоммиченной в `date`. Команда проекта заменяет
/// шаги cargo: отказ ждёт шаг заявок, проход — мимо него.
fn repo_with(name: &str, record: &str, date: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    repo.write("doc/intake/i-ask.rs", record);
    commit_at(&repo, date, "[CHORE](cli): заявка");
    repo
}

fn expired(run: &Run) -> bool {
    run.output().contains("intake-expired")
}

/// Красный до работы: калитки не было, открытая заявка со сроком до даты
/// коммита проходила молча. Отказ называет заявку, её срок и исправление.
#[test]
fn an_open_intake_past_due_fails_the_gate_naming_it_and_its_date() {
    let repo = repo_with(
        "intake-ttl-expired",
        &intake("i-ask", 1, OPEN),
        "2026-10-05",
    );
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: intake"),
        "{}",
        run.output()
    );
    assert!(
        run.verdict().ends_with("[intake-expired]"),
        "{}",
        run.output()
    );
    let out = run.output();
    assert!(out.contains("i-ask"), "{out}");
    assert!(out.contains("2026-10-01"), "{out}");
    let fix = out
        .lines()
        .find(|line| line.starts_with("fix: "))
        .unwrap_or_else(|| panic!("нет строки fix:\n{out}"));
    for word in ["BecameWork", "DecidedBy", "Rejected", "Dacc-Loosen"] {
        assert!(fix.contains(word), "{word}: {fix}");
    }
}

/// Срок в день коммита и позже — ещё не истёк; решённая заявка не истекает.
#[test]
fn due_on_or_after_the_commit_date_passes_and_a_decided_intake_never_expires() {
    let rejected = "IntakeOutcome::Rejected { reason: NonEmptyStr::new(\"не нужно\") }";
    for (case, due, outcome) in [
        ("same-day", 5, OPEN),
        ("later", 6, OPEN),
        ("rejected", 1, rejected),
        (
            "decided",
            1,
            "IntakeOutcome::DecidedBy(crate::adr::adr_2026_065)",
        ),
        (
            "became-work",
            1,
            "IntakeOutcome::BecameWork(crate::work::w_dec)",
        ),
    ] {
        let repo = repo_with(
            &format!("intake-ttl-pass-{case}"),
            &intake("i-ask", due, outcome),
            "2026-10-05",
        );
        let run = repo.tool(&["gate"]);
        assert!(!expired(&run), "{case}: {}", run.output());
    }
}

/// Дата берётся у коммита, а не из часов: заявка со сроком 2026-10-01 при
/// коммите 2026-09-20 не истекла, сколько бы ни было на часах.
#[test]
fn the_verdict_follows_the_commit_date_and_not_the_clock() {
    let repo = repo_with("intake-ttl-clock", &intake("i-ask", 1, OPEN), "2026-09-20");
    let run = repo.tool(&["gate"]);
    assert!(!expired(&run), "{}", run.output());

    // Следующий коммит позже срока — тот же файл, другая дата, другой вердикт.
    repo.write("note.txt", "x\n");
    commit_at(&repo, "2026-10-02", "[CHORE](cli): позже срока");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(expired(&run), "{}", run.output());

    // `--at` называет коммит, чья дата судит: прежний коммит ещё до срока.
    let run = repo.tool(&["gate", "--at", "HEAD~1"]);
    assert!(!expired(&run), "{}", run.output());
}

/// Коммит с датой раньше родителя не отодвигает часы: «сегодня» — большая из
/// дат коммита и его первого родителя. Заявка со сроком 2026-10-01 истекла на
/// дату родителя (2026-10-05), и коммит с датой 2026-09-20 её не воскрешает.
#[test]
fn a_backdated_commit_cannot_move_the_clock_before_its_parent() {
    let repo = repo_with(
        "intake-ttl-backdated",
        &intake("i-ask", 1, OPEN),
        "2026-10-05",
    );
    repo.write("note.txt", "x\n");
    commit_at(&repo, "2026-09-20", "[CHORE](cli): задним числом");
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(expired(&run), "{}", run.output());
    assert!(run.output().contains("2026-10-05"), "{}", run.output());

    // Родитель, взятый сам по себе, судится по своей дате.
    let run = repo.tool(&["gate", "--at", "HEAD~1"]);
    assert!(expired(&run), "{}", run.output());
}

/// Опора ослабления: заявка со сроком 2026-10-15 и хук commit-msg.
fn loosening_base(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("doc/intake/i-ask.rs", &intake("i-ask", 15, OPEN));
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    repo
}

fn message(trailer: Option<&str>) -> String {
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    format!("[FEAT](cli): изменение\n\nDacc-Work: w-dec\n{extra}")
}

fn commit(repo: &TempRepo, trailer: Option<&str>) -> Run {
    let file = repo.outside("message.txt", &message(trailer));
    repo.tool(&[
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
        "doc/intake/i-ask.rs",
    ])
}

fn head(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

/// Продление срока без причины отказано ручкой с обоими сроками; с причиной
/// принято — путь commit и путь `msg-check --range`.
#[test]
fn extending_the_due_date_is_a_loosening_that_needs_a_reason() {
    let knob = "intake i-ask: due extended (2026-10-15 → 2026-10-30)";
    let extended = intake("i-ask", 30, OPEN);

    let repo = loosening_base("intake-ttl-extend-hook");
    let before = head(&repo);
    repo.write("doc/intake/i-ask.rs", &extended);
    for trailer in [None, Some("Dacc-Loosen:")] {
        let run = commit(&repo, trailer);
        assert_eq!(run.code, 4, "{trailer:?}: {}", run.output());
        assert!(
            run.output().contains("loosening-unstated"),
            "{}",
            run.output()
        );
        assert!(run.output().contains(knob), "{}", run.output());
        assert_eq!(head(&repo), before, "коммит создан");
    }
    let run = commit(&repo, Some("Dacc-Loosen: пилот просил отсрочку"));
    assert_eq!(run.code, 0, "{}", run.output());
    assert_ne!(head(&repo), before, "коммит не создан");

    for (case, trailer) in [("bare", None), ("stated", Some("Dacc-Loosen: отсрочка"))] {
        let repo = loosening_base(&format!("intake-ttl-extend-range-{case}"));
        let before = head(&repo);
        repo.write("doc/intake/i-ask.rs", &extended);
        repo.git(&["add", "-A"]);
        repo.git(&["commit", "-q", "--no-verify", "-m", &message(trailer)]);
        let run = repo.tool(&["msg-check", "--range", &format!("{before}..HEAD")]);
        if trailer.is_none() {
            assert_eq!(run.code, 1, "{}", run.output());
            assert!(run.stderr.contains(knob), "{}", run.output());
        } else {
            assert_eq!(run.code, 0, "{}", run.output());
        }
    }
}

/// Сокращение срока — ужесточение, трейлер не нужен.
#[test]
fn shortening_the_due_date_is_a_tightening() {
    let repo = loosening_base("intake-ttl-shorten");
    let before = head(&repo);
    repo.write("doc/intake/i-ask.rs", &intake("i-ask", 10, OPEN));
    let run = commit(&repo, None);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_ne!(head(&repo), before, "коммит не создан");
}

/// Status: открытые заявки в пределах семи дней до срока и истёкшие; решённые
/// и далёкие не показываются. День коммита — 2026-10-05.
#[test]
fn status_lists_open_intakes_near_due_and_expired_ones() {
    let repo = TempRepo::new("intake-ttl-status");
    repo.write("doc/journal/README.md", "журнал\n");
    let rejected = "IntakeOutcome::Rejected { reason: NonEmptyStr::new(\"не нужно\") }";
    for (id, day, outcome) in [
        ("i-soon", 10, OPEN),
        ("i-edge", 12, OPEN),
        ("i-far", 13, OPEN),
        ("i-late", 1, OPEN),
        ("i-done", 1, rejected),
    ] {
        repo.write(&format!("doc/intake/{id}.rs"), &intake(id, day, outcome));
    }
    commit_at(&repo, "2026-10-05", "[CHORE](cli): заявки");

    let run = repo.tool(&["status"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let out = run.stdout.clone();
    assert!(out.contains("intakes:"), "{out}");
    assert!(out.contains("i-late expired 2026-10-01"), "{out}");
    assert!(out.contains("i-soon due 2026-10-10"), "{out}");
    assert!(out.contains("i-edge due 2026-10-12"), "{out}");
    assert!(!out.contains("i-far"), "{out}");
    assert!(!out.contains("i-done"), "{out}");
    assert_eq!(run.verdict(), "STATUS OK (3 items)", "{out}");
    assert!(out.contains("next: cargo dacc gate\n"), "{out}");

    let json = repo.tool(&["status", "--format", "json"]);
    assert_eq!(json.code, 0, "{}", json.output());
    assert!(json.stdout.contains("\"intakes\": ["), "{}", json.stdout);
    assert!(
        json.stdout.contains("\"state\": \"expired\""),
        "{}",
        json.stdout
    );
    assert!(
        json.stdout.contains("\"state\": \"near\""),
        "{}",
        json.stdout
    );
}

/// Опора для удаления: заявка `i-ask` с исходом `outcome` и сроком 2026-10-01.
fn deletion_base(name: &str, outcome: &str) -> TempRepo {
    let repo = loosening_base(name);
    repo.write("doc/intake/i-ask.rs", &intake("i-ask", 1, outcome));
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", &message(None)]);
    repo
}

/// Открытая заявка уходит из реестра только исходом: удаление или переименование
/// открытой записи — ручка ослабления; решённую запись удалять свободно.
#[test]
fn removing_an_open_intake_is_a_loosening_but_a_decided_one_goes_free() {
    let knob = "intake i-ask: removed while open";
    for (case, rename) in [("delete", false), ("rename", true)] {
        let repo = deletion_base(&format!("intake-ttl-remove-{case}"), OPEN);
        let before = head(&repo);
        std::fs::remove_file(repo.path("doc/intake/i-ask.rs")).expect("запись удалена");
        let mut paths = vec!["doc/intake/i-ask.rs"];
        if rename {
            repo.write("doc/intake/i-new.rs", &intake("i-new", 20, OPEN));
            paths.push("doc/intake/i-new.rs");
        }
        let send = |trailer: Option<&str>| {
            let file = repo.outside("message.txt", &message(trailer));
            let mut args = vec![
                "commit",
                "--no-regen",
                "-F",
                file.to_str().expect("UTF-8"),
                "--",
            ];
            args.extend_from_slice(&paths);
            repo.tool(&args)
        };
        for trailer in [None, Some("Dacc-Loosen:")] {
            let run = send(trailer);
            assert_eq!(run.code, 4, "{case} {trailer:?}: {}", run.output());
            assert!(
                run.output().contains("loosening-unstated"),
                "{}",
                run.output()
            );
            assert!(run.output().contains(knob), "{}", run.output());
            assert_eq!(head(&repo), before, "коммит создан");
        }
        let run = send(Some("Dacc-Loosen: заявка снята владельцем"));
        assert_eq!(run.code, 0, "{case}: {}", run.output());
        assert_ne!(head(&repo), before, "коммит не создан");
    }

    // Путь `msg-check --range`.
    let repo = deletion_base("intake-ttl-remove-range", OPEN);
    let before = head(&repo);
    std::fs::remove_file(repo.path("doc/intake/i-ask.rs")).expect("запись удалена");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", &message(None)]);
    let run = repo.tool(&["msg-check", "--range", &format!("{before}..HEAD")]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(run.stderr.contains(knob), "{}", run.output());

    // Решённая запись уходит без трейлера.
    let rejected = "IntakeOutcome::Rejected { reason: NonEmptyStr::new(\"не нужно\") }";
    let repo = deletion_base("intake-ttl-remove-decided", rejected);
    let before = head(&repo);
    std::fs::remove_file(repo.path("doc/intake/i-ask.rs")).expect("запись удалена");
    let file = repo.outside("message.txt", &message(None));
    let run = repo.tool(&[
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("UTF-8"),
        "--",
        "doc/intake/i-ask.rs",
    ]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_ne!(head(&repo), before, "коммит не создан");
}

/// Закрытые исходы решения 69 (работа w-intake-outcomes): «отвечено» записью
/// знания и «принято к сведению» для наблюдения. Вид и исход заявки; срок у
/// всех давно истёк.
const CLOSED: [(&str, &str, &str); 4] = [
    (
        "answered-adr",
        "Request",
        "IntakeOutcome::Answered { by: KnowledgeRef::Adr(crate::adr::adr_2026_065) }",
    ),
    (
        "answered-rfc",
        "Question",
        "IntakeOutcome::Answered { by: KnowledgeRef::Rfc(crate::rfc::rfc_2026_002) }",
    ),
    (
        "answered-invariant",
        "Question",
        "IntakeOutcome::Answered { by: KnowledgeRef::Invariant(crate::invariant::i_access_answers) }",
    ),
    (
        "noted",
        "Observation",
        "IntakeOutcome::Noted { reason: NonEmptyStr::new(\"действий не нужно\") }",
    ),
];

/// Красный до работы: калитка не знала исходов `Answered` и `Noted` и
/// отказывала записи как нечитаемой («unknown intake outcome»). Закрытая
/// заявка не истекает, как `Rejected` и `DecidedBy`, сколько бы ни прошло.
#[test]
fn answered_and_noted_intakes_are_closed_and_never_expire() {
    for (case, kind, outcome) in CLOSED {
        let repo = repo_with(
            &format!("intake-outcomes-gate-{case}"),
            &intake_of("i-ask", 1, kind, outcome),
            "2026-10-05",
        );
        let run = repo.tool(&["gate"]);
        let out = run.output();
        assert!(!expired(&run), "{case}: {out}");
        assert!(!out.contains("unknown intake outcome"), "{case}: {out}");
        // Репозиторий без Cargo.toml: калитка проходит шаг заявок и останавливается
        // позже, на старте сборки, а не на заявке.
        assert!(
            !run.verdict().contains("intake") && !run.verdict().contains("[step-failed]"),
            "{case}: {out}"
        );
    }
}

/// `status` не называет закрытые заявки и не считает их нечитаемыми: истёкшая
/// открытая названа, а `Answered` и `Noted` того же возраста — нет.
#[test]
fn status_skips_answered_and_noted_intakes() {
    let repo = TempRepo::new("intake-outcomes-status");
    repo.write("doc/journal/README.md", "журнал\n");
    repo.write("doc/intake/i-late.rs", &intake("i-late", 1, OPEN));
    for (case, kind, outcome) in CLOSED {
        let id = format!("i-{case}");
        repo.write(
            &format!("doc/intake/{id}.rs"),
            &intake_of(&id, 1, kind, outcome),
        );
    }
    commit_at(&repo, "2026-10-05", "[CHORE](cli): заявки");

    let run = repo.tool(&["status"]);
    let out = run.stdout.clone();
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(out.contains("i-late expired 2026-10-01"), "{out}");
    assert!(!out.contains("cannot be checked"), "{out}");
    for (case, ..) in CLOSED {
        assert!(!out.contains(&format!("i-{case}")), "{case}: {out}");
    }
    assert_eq!(run.verdict(), "STATUS OK (1 items)", "{out}");
}

/// Ручка «удалена, пока открыта» относится только к `Open`: закрытую
/// `Answered` или `Noted` заявку удалять свободно, без трейлера.
#[test]
fn removing_an_answered_or_noted_intake_goes_free() {
    for (case, kind, outcome) in CLOSED {
        let repo = loosening_base(&format!("intake-outcomes-remove-{case}"));
        repo.write("doc/intake/i-ask.rs", &intake_of("i-ask", 1, kind, outcome));
        repo.git(&["add", "-A"]);
        repo.git(&["commit", "-q", "--no-verify", "-m", &message(None)]);
        let before = head(&repo);
        std::fs::remove_file(repo.path("doc/intake/i-ask.rs")).expect("запись удалена");
        let run = commit(&repo, None);
        assert_eq!(run.code, 0, "{case}: {}", run.output());
        assert_ne!(head(&repo), before, "{case}: коммит не создан");
    }
}
