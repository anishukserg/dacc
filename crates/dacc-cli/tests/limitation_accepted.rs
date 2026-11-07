//! Статус ограничения в командах чтения и закрытия (ADR-2026-078, работы
//! w-limitation-accepted и w-1-1-0-limitation-status): `status` называет число принятых
//! ограничений, `ls limitation` называет статусы `live`, `accepted`, `resolved` и `unreadable`
//! (значение, которое не одна из трёх литеральных форм) и показывает причину или работу после
//! заголовка, `show` показывает её как часть записи, срез закрывается без работы Divergence,
//! а `work new` на принятое ограничение пишет файл, который отвергнет сборка. Настоящие
//! команды на временном репозитории, а не вызовы функций.

mod common;
mod work_support;

use common::json::{parse, Json};
use common::{Run, TempRepo};
use work_support::{assert_ok, minimal_crate, planned_repo};

/// Запись ограничения: статус — вариант перечисления в секции после `;`, текст секции — как есть.
fn limitation(slug: &str, title: &str, section: &str) -> String {
    format!(
        "dacc_work::limitation!({slug:?},\n    title: NonEmptyStr::new({title:?}),\n    \
         violated: NonEmptyStr::new(\"Расхождение\"){section}\n);\n"
    )
}

fn accepted(reason: &str) -> String {
    format!(";\n    status: LimitationStatus::Accepted(NonEmptyStr::new({reason:?}))")
}

fn resolved(work: &str) -> String {
    format!(";\n    status: LimitationStatus::Resolved(crate::work::{work})")
}

/// Репозиторий с планом и ограничениями: принятое, обычное, явно живое и
/// запись со «статусом» только в комментарии — три последних живые.
fn with_limitations(name: &str) -> TempRepo {
    let repo = planned_repo(name);
    for (slug, title, section) in [
        (
            "l-skip",
            "Вложенные каталоги не читаются",
            // Запятая и точка с запятой внутри причины не обрывают значение.
            accepted("не чиним; цена выше, чем польза"),
        ),
        ("l-open", "Открытое ограничение", String::new()),
        (
            "l-none",
            "Статус не назван",
            ";\n    status: LimitationStatus::Live".to_owned(),
        ),
        (
            "l-comment",
            "Статус в комментарии",
            // Комментарий записи поля не подделывает.
            "\n    // status: LimitationStatus::Accepted(NonEmptyStr::new(\"фальшь\"))".to_owned(),
        ),
    ] {
        repo.write(
            &format!("doc/limitation/{slug}.rs"),
            &limitation(slug, title, &section),
        );
    }
    repo
}

fn run(repo: &TempRepo, args: &[&str]) -> Run {
    let run = repo.tool(args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.output());
    run
}

fn json(repo: &TempRepo, args: &[&str]) -> Json {
    parse(&run(repo, args).stdout)
}

/// Прежние ключи ответа `status --format json`, в прежнем порядке.
const STATUS_KEYS: [&str; 12] = [
    "schema",
    "in_flight",
    "review_snapshots",
    "stale",
    "rules",
    "debt",
    "intakes",
    "slices_ready",
    "more",
    "next",
    "items",
    "verdict",
];

/// Без принятых ограничений текстовый ответ `status` тот же, что без ограничений вовсе: строки о
/// принятых нет, и чистое дерево остаётся чистым.
#[test]
fn status_without_accepted_limitations_is_the_old_answer() {
    let bare = planned_repo("limitation-status-bare");
    let plain = planned_repo("limitation-status-plain");
    plain.write(
        "doc/limitation/l-open.rs",
        &limitation("l-open", "Открытое ограничение", ""),
    );
    let (bare, plain) = (run(&bare, &["status"]), run(&plain, &["status"]));
    assert_eq!(bare.stdout, plain.stdout);
    assert!(!plain.stdout.contains("accepted"), "{}", plain.stdout);
    assert_eq!(plain.verdict(), "STATUS OK (clean)", "{}", plain.output());
}

/// Ответ `status --format json` репозитория плана без ограничений в прежнем виде, байт в байт.
const OLD_STATUS_JSON: &str = "{\"schema\": \"dacc-status\", \"in_flight\": [], \"review_snapshots\": [], \"stale\": [], \"rules\": {\"checked\": false, \"note\": \"not checked (no rule projections or workspace snapshot)\", \"members_checked\": 0, \"violations\": 0, \"members\": []}, \"debt\": {\"known\": 0, \"capacity\": null}, \"intakes\": [], \"slices_ready\": [], \"more\": {\"in_flight\": 0, \"review_snapshots\": 0, \"stale\": 0, \"rules\": 0, \"intakes\": 0, \"slices_ready\": 0}, \"next\": \"cargo dacc work next\", \"items\": 0, \"verdict\": \"STATUS OK (clean)\"}\n";

/// JSON без принятых ограничений несёт число 0 новым ключом, а прежние ключи стоят как стояли:
/// без нового ключа ответ равен прежнему байт в байт.
#[test]
fn status_json_always_carries_the_count_and_keeps_the_old_keys() {
    let repo = planned_repo("limitation-status-json-zero");
    let stdout = run(&repo, &["status", "--format", "json"]).stdout;
    assert_eq!(
        stdout.replace("\"accepted_limitations\": 0, ", ""),
        OLD_STATUS_JSON
    );
    let answer = parse(&stdout);
    assert_eq!(answer.get("accepted_limitations").number(), Some(0));
    let keys: Vec<&str> = answer
        .keys()
        .into_iter()
        .filter(|key| *key != "accepted_limitations")
        .collect();
    assert_eq!(keys, STATUS_KEYS);
}

/// Принятые ограничения посчитаны: из четырёх записей принято одно; строка текста называет число и
/// команду, как их увидеть; чистота дерева не меняется, потому что делать с ними нечего.
#[test]
fn status_counts_the_accepted_limitations() {
    let repo = with_limitations("limitation-status-count");
    let text = run(&repo, &["status"]);
    assert!(
        text.stdout
            .contains("accepted limitations: 1 (cargo dacc ls limitation --status accepted)\n"),
        "{}",
        text.output()
    );
    assert_eq!(text.verdict(), "STATUS OK (clean)", "{}", text.output());
    assert!(
        text.stdout.contains("next: cargo dacc work next\n"),
        "{}",
        text.output()
    );
    assert!(text.stdout.len() <= 2048, "{}", text.stdout.len());
    let answer = json(&repo, &["status", "--format", "json"]);
    assert_eq!(answer.get("accepted_limitations").number(), Some(1));
    assert_eq!(answer.get("items").number(), Some(0));
}

/// Два принятых — два: счёт идёт по записям, а не по самому факту.
#[test]
fn status_counts_every_accepted_record() {
    let repo = with_limitations("limitation-status-two");
    repo.write(
        "doc/limitation/l-also.rs",
        &limitation("l-also", "Ещё одно", &accepted("и это не чиним")),
    );
    let answer = json(&repo, &["status", "--format", "json"]);
    assert_eq!(answer.get("accepted_limitations").number(), Some(2));
    let text = run(&repo, &["status"]);
    assert!(
        text.stdout.contains("accepted limitations: 2 ("),
        "{}",
        text.output()
    );
}

/// `ls limitation`: статус принятого — `accepted`, причина — после заголовка; живые — `live` и
/// один заголовок, прочерка вид не выдаёт. Секцию после `;` читает разбор полей записи,
/// а не подстрока. Снятое называет работу.
#[test]
fn ls_names_the_status_and_shows_the_reason_after_the_title() {
    let repo = with_limitations("limitation-ls");
    repo.write(
        "doc/limitation/l-fixed.rs",
        &limitation("l-fixed", "Починенное", &resolved("w_001")),
    );
    let out = run(&repo, &["ls", "limitation"]).stdout;
    assert_eq!(
        out,
        "l-comment  live  Статус в комментарии\n\
         l-fixed  resolved  Починенное — w-001\n\
         l-none  live  Статус не назван\n\
         l-open  live  Открытое ограничение\n\
         l-skip  accepted  Вложенные каталоги не читаются — не чиним; цена выше, чем польза\n"
    );
}

/// `--status accepted` отбирает принятые, без учёта регистра, как у остальных видов;
/// `live` — живые, `resolved` — снятые.
#[test]
fn ls_status_selects_the_accepted_ones() {
    let repo = with_limitations("limitation-ls-status");
    repo.write(
        "doc/limitation/l-fixed.rs",
        &limitation("l-fixed", "Починенное", &resolved("w_001")),
    );
    for wanted in ["accepted", "ACCEPTED"] {
        let out = run(&repo, &["ls", "limitation", "--status", wanted]).stdout;
        assert_eq!(
            out,
            "l-skip  accepted  Вложенные каталоги не читаются — не чиним; цена выше, чем польза\n"
        );
    }
    let rest = run(&repo, &["ls", "limitation", "--status", "live"]).stdout;
    assert_eq!(rest.lines().count(), 3, "{rest}");
    assert!(!rest.contains("l-skip"), "{rest}");
    assert!(!rest.contains("l-fixed"), "{rest}");
    let fixed = run(&repo, &["ls", "limitation", "--status", "resolved"]).stdout;
    assert_eq!(fixed, "l-fixed  resolved  Починенное — w-001\n");
}

/// Причина обрезана так же, как subject в `ls upgrade`: по границе символа, с многоточием, и
/// заголовок цел.
#[test]
fn ls_clips_a_long_reason_like_a_subject() {
    let repo = planned_repo("limitation-ls-clip");
    let long = "ж".repeat(500);
    repo.write(
        "doc/limitation/l-long.rs",
        &limitation("l-long", "Заголовок", &accepted(&long)),
    );
    let out = run(&repo, &["ls", "limitation"]).stdout;
    assert!(
        out.starts_with("l-long  accepted  Заголовок — жжж"),
        "{out}"
    );
    assert!(out.trim_end().ends_with('…'), "{out}");
    assert!(out.len() < 400, "{}", out.len());
}

/// Машинный `ls`: тот же статус и тот же заголовок с причиной.
#[test]
fn ls_json_carries_the_status_and_the_title_with_the_reason() {
    let repo = with_limitations("limitation-ls-json");
    let answer = json(&repo, &["ls", "limitation", "--format", "json"]);
    let records = answer.get("records");
    assert_eq!(
        records.column("id"),
        ["l-comment", "l-none", "l-open", "l-skip"]
    );
    assert_eq!(
        records.column("status"),
        ["live", "live", "live", "accepted"]
    );
    assert_eq!(
        records.column("title")[3],
        "Вложенные каталоги не читаются — не чиним; цена выше, чем польза"
    );
}

/// `show`: принятое называет статус и причину в шапке, а в теле записи причина стоит как
/// написана; живое показано как прежде. Снятое — в тесте ниже.
#[test]
fn show_names_the_reason_as_part_of_the_record() {
    let repo = with_limitations("limitation-show");
    let text = run(&repo, &["show", "l-skip"]).stdout;
    assert!(
        text.starts_with(
            "limitation l-skip [accepted] Вложенные каталоги не читаются — не чиним; цена выше, чем польза\n"
        ),
        "{text}"
    );
    assert!(
        text.contains("status: LimitationStatus::Accepted(NonEmptyStr::new(\"не чиним; цена выше, чем польза\"))"),
        "{text}"
    );
    let plain = run(&repo, &["show", "l-open"]).stdout;
    assert!(
        plain.starts_with("limitation l-open [live] Открытое ограничение\n"),
        "{plain}"
    );
    let answer = json(&repo, &["show", "l-skip", "--format", "json"]);
    assert_eq!(answer.get("status").text(), "accepted");
    assert!(
        answer
            .get("text")
            .text()
            .contains("status: LimitationStatus::Accepted("),
        "{answer:?}"
    );
}

/// `show` снятого ограничения: шапка называет состояние `resolved` и работу, снявшую его, тело —
/// запись как написана; машинный ответ называет то же состояние, а `ls` в машинном виде — работу
/// после заголовка.
#[test]
fn show_names_the_work_of_a_resolved_limitation() {
    let repo = with_limitations("limitation-show-resolved");
    repo.write(
        "doc/limitation/l-fixed.rs",
        &limitation("l-fixed", "Починенное", &resolved("w_001")),
    );
    let text = run(&repo, &["show", "l-fixed"]).stdout;
    assert!(
        text.starts_with("limitation l-fixed [resolved] Починенное — w-001\n"),
        "{text}"
    );
    assert!(
        text.contains("status: LimitationStatus::Resolved(crate::work::w_001)"),
        "{text}"
    );
    let answer = json(&repo, &["show", "l-fixed", "--format", "json"]);
    assert_eq!(answer.get("status").text(), "resolved");
    assert!(
        answer
            .get("text")
            .text()
            .contains("LimitationStatus::Resolved(crate::work::w_001)"),
        "{answer:?}"
    );
    let records = json(&repo, &["ls", "limitation", "--format", "json"]);
    let records = records.get("records");
    let at = records
        .column("id")
        .iter()
        .position(|id| *id == "l-fixed")
        .expect("l-fixed in ls");
    assert_eq!(records.column("status")[at], "resolved");
    assert_eq!(records.column("title")[at], "Починенное — w-001");
}

/// Статус, который CLI не читает как одну из трёх литеральных форм, называется `unreadable`.
/// Компилятор видит принятым и `status: HIDDEN` через const, и условие `if true { … }`; CLI не
/// вычисляет выражений, и назвать такое ограничение живым значило бы врать читающему. Оно не
/// живое и не принятое: `status` его не считает, `--status live` и `--status accepted` его не
/// выдают, а `--status unreadable` выдаёт.
#[test]
fn a_status_that_is_not_a_literal_form_is_unreadable() {
    let repo = planned_repo("limitation-unreadable");
    repo.write(
        "doc/limitation/l-const.rs",
        &format!(
            "const HIDDEN: LimitationStatus =\n    LimitationStatus::Accepted(NonEmptyStr::new(\"спрятано\"));\n\n{}",
            limitation("l-const", "Спрятано в const", ";\n    status: HIDDEN")
        ),
    );
    repo.write(
        "doc/limitation/l-if.rs",
        &limitation(
            "l-if",
            "Спрятано в условии",
            ";\n    status: if true {\n        LimitationStatus::Accepted(NonEmptyStr::new(\"спрятано\"))\n    } else {\n        LimitationStatus::Live\n    }",
        ),
    );
    repo.write(
        "doc/limitation/l-open.rs",
        &limitation("l-open", "Открытое ограничение", ""),
    );
    repo.write(
        "doc/limitation/l-skip.rs",
        &limitation("l-skip", "Принятое", &accepted("не чиним")),
    );
    let all = run(&repo, &["ls", "limitation"]).stdout;
    assert_eq!(
        all,
        "l-const  unreadable  Спрятано в const\n\
         l-if  unreadable  Спрятано в условии\n\
         l-open  live  Открытое ограничение\n\
         l-skip  accepted  Принятое — не чиним\n"
    );
    let unreadable = run(&repo, &["ls", "limitation", "--status", "unreadable"]).stdout;
    assert_eq!(
        unreadable,
        "l-const  unreadable  Спрятано в const\nl-if  unreadable  Спрятано в условии\n"
    );
    let live = run(&repo, &["ls", "limitation", "--status", "live"]).stdout;
    assert_eq!(live, "l-open  live  Открытое ограничение\n");
    let only = run(&repo, &["ls", "limitation", "--status", "accepted"]).stdout;
    assert_eq!(only, "l-skip  accepted  Принятое — не чиним\n");
    let shown = run(&repo, &["show", "l-const"]).stdout;
    assert!(
        shown.starts_with("limitation l-const [unreadable] Спрятано в const\n"),
        "{shown}"
    );
    let status = json(&repo, &["status", "--format", "json"]);
    assert_eq!(status.get("accepted_limitations").number(), Some(1));
}

/// Принятое ограничение не держит срез: работ Divergence у него нет, и срез, чьи работы
/// завершены, закрывается. Держала его работа-заглушка — незавершённая работа Divergence, —
/// а не запись ограничения.
#[test]
fn an_accepted_limitation_does_not_hold_a_slice() {
    let repo = with_limitations("limitation-slice");
    minimal_crate(&repo);
    repo.commit_work("[CHORE](cli): минимальный крейт и ограничения", "w-001");
    assert_ok(&repo.tool(&["work", "drop", "w-001", "--reason", "снята"]));
    assert_ok(&repo.tool(&["work", "drop", "w-002", "--reason", "снята"]));
    let status = run(&repo, &["status"]);
    assert!(
        status
            .stdout
            .contains("s-001 all works finished: cargo dacc slice close s-001"),
        "{}",
        status.output()
    );
    assert!(
        status.stdout.contains("accepted limitations: 1 ("),
        "{}",
        status.output()
    );
    assert_ok(&repo.tool(&["slice", "close", "s-001"]));
}

/// Контраст: срез держит незавершённая работа Divergence на обычное ограничение, как и раньше.
#[test]
fn an_unfinished_divergence_work_still_holds_the_slice() {
    let repo = with_limitations("limitation-slice-held");
    minimal_crate(&repo);
    repo.write(
        "doc/work/w-div.rs",
        "dacc_work::work!(3,\n    title: NonEmptyStr::new(\"Заглушка\"),\n    slice: crate::slice::s-001,\n    \
         origin: WorkOrigin::Divergence { specification: crate::rfc::rfc_001, limitation: crate::limitation::l_open },\n    \
         taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    repo.commit_work("[CHORE](cli): минимальный крейт и заглушка", "w-001");
    assert_ok(&repo.tool(&["work", "drop", "w-001", "--reason", "снята"]));
    assert_ok(&repo.tool(&["work", "drop", "w-002", "--reason", "снята"]));
    let refused = repo.tool(&["slice", "close", "s-001"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(refused.verdict().contains("w-div"), "{}", refused.output());
}

/// `work new --origin divergence` на принятое ограничение: генератор текста записей не читает
/// ограничений — он пишет файл работы и отвечает успехом, как и на ограничение, которого нет.
/// Отказывает сборка реестра (тест сборки в dacc-scan): состояние судит компилятор, а не команда.
#[test]
fn work_new_divergence_on_an_accepted_limitation_writes_the_file() {
    let repo = with_limitations("limitation-work-new");
    for (id, limitation) in [("w-claim", "l-skip"), ("w-ghost", "l-missing")] {
        let run = repo.tool(&[
            "work",
            "new",
            id,
            "--slice",
            "s-001",
            "--title",
            "Работа",
            "--outcome",
            "Исход",
            "--taxon",
            "cli",
            "--radius",
            "local",
            "--origin",
            "divergence",
            "--rfc",
            "rfc-001",
            "--limitation",
            limitation,
        ]);
        assert_eq!(run.code, 0, "{}", run.output());
        let text = std::fs::read_to_string(repo.path(&format!("doc/work/{id}.rs"))).unwrap();
        let ident = limitation.replace('-', "_");
        assert!(
            text.contains(&format!("limitation: crate::limitation::{ident} }}")),
            "{text}"
        );
    }
}
