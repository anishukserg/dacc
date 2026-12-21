//! Отказы `work new` (работа w-trial-refusals, находки пробного перевода пилота B): запись, которая
//! не соберёт реестр, не пишется. Работа в закрытом срезе и работа Toil выше Local отказываются
//! сразу; недостающие обязательные флаги называются разом, а не по одному за вызов; радиус читается
//! без учёта регистра.
//!
//! Срез закрывает событие журнала, написанное в `doc/journal.toml` сценария: состояние среза
//! читает свёртка журнала, как у `work state`. Чего тест не доказывает: что реестр с такой записью
//! не собирается (это делает скан при сборке, текст отказа взят из пробного перевода).
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]

use crate::common;
use crate::work_support;

use common::{Run, TempRepo};
use work_support::planned_repo;

/// Событие закрытия среза `s-001` в журнале.
const CLOSED: &str =
    "[[events]]\nevent = \"closed\"\nslice = \"s-001\"\nat = \"2026-11-02T23:33:55Z\"\n";

/// Полный набор флагов `work new` для работы-спецификации; `radius` и `slice` подменяются.
fn args<'a>(id: &'a str, slice: &'a str, radius: &'a str) -> Vec<&'a str> {
    vec![
        "work",
        "new",
        id,
        "--slice",
        slice,
        "--title",
        "Работа",
        "--outcome",
        "Исход",
        "--taxon",
        "cli",
        "--radius",
        radius,
        "--origin",
        "specification",
        "--rfc",
        "rfc-001",
    ]
}

/// Строка вердикта и строка `fix:` отказа.
fn fix_of(run: &Run) -> String {
    run.stdout
        .lines()
        .find_map(|line| line.strip_prefix("fix: "))
        .unwrap_or_default()
        .to_owned()
}

fn nothing_written(repo: &TempRepo, id: &str) {
    assert!(!repo.path(&format!("doc/work/{id}.rs")).exists(), "{id}");
    let measure = std::fs::read_to_string(repo.path("doc/work-new.tsv")).unwrap_or_default();
    assert!(!measure.contains(id), "{measure}");
}

/// Работа в закрытом срезе отказывается: текст называет срез и событие, совет — завести новый.
#[test]
fn work_in_a_closed_slice_is_refused_and_advises_a_new_slice() {
    let repo = planned_repo("trial-new-closed-slice");
    repo.write("doc/journal.toml", CLOSED);
    let run = repo.tool(&args("w-late", "s-001", "local"));
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict()
            .starts_with("WORK REFUSED: slice s-001 is closed by event "),
        "{}",
        run.output()
    );
    assert!(
        run.verdict()
            .ends_with(": a closed slice takes no new work [work-in-closed-slice]"),
        "{}",
        run.output()
    );
    assert_eq!(
        fix_of(&run),
        "add a new slice record next to s-001 (cargo dacc show s-001 shows the form of one), then repeat work new with --slice <the new s-slug>"
    );
    nothing_written(&repo, "w-late");
}

/// Открытый срез принимает работу, как раньше, а закрытый не мешает работе другого среза.
#[test]
fn an_open_slice_still_takes_the_work() {
    let repo = planned_repo("trial-new-open-slice");
    repo.write("doc/journal.toml", CLOSED);
    repo.write(
        "doc/slice/s-002.rs",
        "dacc_work::slice!(2,\n    title: NonEmptyStr::new(\"Второй срез\"),\n    specification: crate::rfc::rfc_001,\n);\n",
    );
    let run = repo.tool(&args("w-fresh", "s-002", "local"));
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(repo.path("doc/work/w-fresh.rs").exists());
}

/// Работа Toil выше Local отказывается сразу: запись, которая не соберётся, не пишется.
#[test]
fn a_toil_work_above_local_is_refused_at_once() {
    let repo = planned_repo("trial-new-toil-radius");
    for radius in ["crate", "Contract", "persistent", "IRREVERSIBLE"] {
        let run = repo.tool(&[
            "work",
            "new",
            "w-toil",
            "--slice",
            "s-001",
            "--title",
            "Хлопоты",
            "--outcome",
            "Исход",
            "--taxon",
            "cli",
            "--radius",
            radius,
            "--origin",
            "toil",
            "--justification",
            "ручной труд",
        ]);
        assert_eq!(run.code, 2, "{radius}: {}", run.output());
        assert_eq!(
            run.verdict(),
            "WORK REFUSED: --origin toil takes --radius local: a Toil work cannot declare a radius above Local, and the registry does not build with one [toil-above-local]",
            "{radius}"
        );
        assert_eq!(
            fix_of(&run),
            "pass --radius local, or take the origin that fits the work (decision, specification, defect, request, …) when its radius is wider",
            "{radius}"
        );
        nothing_written(&repo, "w-toil");
    }
    // Local, в любом регистре, проходит.
    let run = repo.tool(&[
        "work",
        "new",
        "w-toil",
        "--slice",
        "s-001",
        "--title",
        "Хлопоты",
        "--outcome",
        "Исход",
        "--taxon",
        "cli",
        "--radius",
        "LOCAL",
        "--origin",
        "toil",
        "--justification",
        "труд",
    ]);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Все недостающие обязательные флаги названы одним отказом, в порядке использования; флаги
/// происхождения называются вместе с общими.
#[test]
fn every_missing_flag_is_named_at_once() {
    let repo = planned_repo("trial-new-missing");
    let run = repo.tool(&[
        "work", "new", "w-bare", "--slice", "s-001", "--origin", "toil",
    ]);
    assert_eq!(run.code, 2, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "WORK REFUSED: work new needs these flags, which are missing: --title <text>, --outcome <text>, --taxon <Subsystem>, --radius <local|crate|contract|persistent|irreversible>, --justification <text> [usage]"
    );
    // Без единого флага названы все, включая происхождение, чьи флаги тогда неизвестны.
    let run = repo.tool(&["work", "new", "w-bare"]);
    assert_eq!(
        run.verdict(),
        "WORK REFUSED: work new needs these flags, which are missing: --slice <s-slug>, --title <text>, --outcome <text>, --taxon <Subsystem>, --radius <local|crate|contract|persistent|irreversible>, --origin <decision|specification|divergence|defect|request|inquiry|retirement|obligation|toil> [usage]"
    );
    let run = repo.tool(&["work", "new", "--slice", "s-001"]);
    assert!(
        run.verdict()
            .contains("needs these flags, which are missing: a work id <w-slug>, --title"),
        "{}",
        run.output()
    );
    // Дефект без нарушенного обещания и спецификации называет оба.
    let run = repo.tool(&[
        "work",
        "new",
        "w-bare",
        "--slice",
        "s-001",
        "--title",
        "Д",
        "--outcome",
        "И",
        "--taxon",
        "cli",
        "--radius",
        "local",
        "--origin",
        "defect",
    ]);
    assert_eq!(
        run.verdict(),
        "WORK REFUSED: work new needs these flags, which are missing: --rfc <rfc-slug>, --violated <text> [usage]"
    );
    nothing_written(&repo, "w-bare");
}

/// Радиус читается без учёта регистра и пишется в записи с заглавной буквы.
#[test]
fn the_radius_is_read_without_case() {
    let repo = planned_repo("trial-new-radius-case");
    for (id, radius, written) in [
        ("w-a", "Local", "Local"),
        ("w-b", "CRATE", "Crate"),
        ("w-c", "Contract", "Contract"),
    ] {
        let run = repo.tool(&args(id, "s-001", radius));
        assert_eq!(run.code, 0, "{radius}: {}", run.output());
        let record = std::fs::read_to_string(repo.path(&format!("doc/work/{id}.rs"))).unwrap();
        assert!(
            record.contains(&format!("radius: BlastRadius::{written},")),
            "{record}"
        );
    }
    // Чужое значение по-прежнему отказ, и текст называет его как набрано.
    let run = repo.tool(&args("w-d", "s-001", "Wide"));
    assert_eq!(run.code, 2, "{}", run.output());
    assert!(
        run.verdict()
            .contains("--radius is local, crate, contract, persistent or irreversible, not Wide"),
        "{}",
        run.output()
    );
}
