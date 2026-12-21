//! Образец реестра на одном фасаде читает настоящий инструмент (ADR-2026-076, работа
//! w-registry-one-include): образец `examples/frozen-facade` копируется во временный
//! репозиторий, и читающие команды — status, ls, show, refs, work state, map, rules, where —
//! отвечают без отказа и видят записи всех видов, как у образца прежней формы. Записи там
//! написаны `dacc::…` и `use dacc::{…}`, зависимость реестра — один фасад, а `lib.rs` — одна
//! строка include; инструмент читает их по тексту записей, и форма подключения ему не мешает.
//!
//! Два места инструмента зависят от формы реестра и проверены здесь: вызов `check_crate!(` в
//! корне члена с префиксом `dacc::` (шаг правил калитки и проверка ослабления) и версия
//! инструмента по `dacc-work` в `Cargo.lock` (`tool_version.rs`, фасадный проект).
//!
//! Чего тест не доказывает: что записи образца собирает компилятор (это делает калитка) и что
//! команды записи, а не чтения, принимают образец.

use crate::common;
use crate::frozen_tools_support;

use common::frozen::FACADE;
use common::TempRepo;
use frozen_tools_support::Case;

/// Что `ls <вид>` обязан перечислить: идентификаторы записей образца.
const KINDS: [(&str, &[&str]); 16] = [
    ("thrust", &["t-facade"]),
    ("slice", &["s-facade-done", "s-facade-open"]),
    (
        "work",
        &[
            "w-facade-decision",
            "w-facade-divergence",
            "w-facade-obligation",
        ],
    ),
    ("adr", &["adr-2026-001"]),
    ("rfc", &["rfc-2026-001"]),
    ("obligation", &["o-facade"]),
    ("limitation", &["l-facade"]),
    ("upgrade", &["u-facade"]),
    ("invariant", &["i-facade-adversarial"]),
    ("review", &["v-facade-profile"]),
    ("guarantee", &["g-facade"]),
    ("level", &["level-facade"]),
    ("admission", &["a-facade-agent"]),
    ("component", &["c-frozen-facade"]),
    ("intake", &["i-facade-answered"]),
    ("rule", &["r-facade-lines"]),
];

const FACADE_CASE: Case = Case {
    sample: FACADE,
    tag: "facade",
    in_flight: "w-facade-divergence",
    kinds: &KINDS,
    adr_line: "adr-2026-001  Active  Решение образца фасада\n",
    adr_whole: true,
    landed: &["w-facade-decision", "w-facade-obligation"],
    not_landed: "w-facade-divergence",
    show_work: "w-facade-decision",
    show_contains: &[
        "dacc::work!(\"w-facade-decision\"",
        "WorkOrigin::Decision(crate::adr::adr_2026_001)",
    ],
    show_adr_with_section: "adr-2026-001",
    refs_links: &[
        "work w-facade-decision",
        "specification rfc-2026-001",
        "intake i-facade-answered",
        "rule r-facade-lines",
    ],
    states: &[
        ("w-facade-decision", "landed"),
        ("w-facade-obligation", "landed"),
        ("w-facade-divergence", "started"),
    ],
    closed_slice: "s-facade-done",
    map_counters: &["works: 3", "decisions: 1", "specifications: 1"],
    map_json_contains: &[],
    place_file: "examples/frozen-facade/markup.rs",
    place_contains: &["facade-attack", "adr-2026-001", "c-frozen-facade"],
};

fn sample_repo(name: &str) -> TempRepo {
    FACADE.repo(name)
}

/// Положение одним вызовом: работа в полёте названа, устаревшего нет, правила образца проходят.
#[test]
fn status_answers_and_names_the_work_in_flight() {
    frozen_tools_support::status(&FACADE_CASE);
}

/// Каждый вид записи виден в перечне, а статус записи с секцией после `;` читается из значения
/// поля: он стоит последним перед `;`.
#[test]
fn ls_lists_the_records_of_every_kind() {
    frozen_tools_support::ls(&FACADE_CASE);
}

/// Запись показывается текстом в том виде, как она написана через фасад, а связи входят и
/// выходят: решение читают работа, спецификация, заявка и правило.
#[test]
fn show_and_refs_see_the_records_and_their_links() {
    frozen_tools_support::show_and_refs(&FACADE_CASE);
}

/// Состояние работ — свёртка журнала образца: приземлённая, начатая, срез закрыт.
#[test]
fn work_state_and_map_fold_the_journal() {
    frozen_tools_support::work_state_and_map(&FACADE_CASE);
}

/// Правила образца судит инструмент, место в коде отвечает по разметке `dacc::doc_anchor` и
/// `dacc::governed_by`: якорь назван, решение и компонент названы.
#[test]
fn rules_and_where_answer_on_the_sample() {
    frozen_tools_support::rules_and_where(&FACADE_CASE);
}

/// Вызов `dacc::check_crate!();` в корне члена виден шагу правил: образец с вызовом проходит,
/// а без него — отказ называет член и корень. Поиск идёт по тексту корня, и префикс `dacc::` ему
/// не мешает, как и строка `include!` рядом.
#[test]
fn the_rules_step_sees_the_facade_call_of_check_crate() {
    let repo = sample_repo("facade-call");
    let root = "examples/frozen-facade/lib.rs";
    let text = std::fs::read_to_string(repo.path(root)).expect("корень члена");
    assert!(text.contains("\ndacc::check_crate!();\n"), "{text}");
    let with_call = repo.tool(&["rules"]);
    assert_eq!(with_call.code, 0, "{}", with_call.output());
    let without = text.replace("\ndacc::check_crate!();\n", "\n// dacc::check_crate!();\n");
    repo.write(root, &without);
    let run = repo.tool(&["rules"]);
    assert_eq!(run.code, 1, "{}", run.output());
    let output = run.output();
    assert!(output.contains("frozen-facade"), "{output}");
    assert!(
        output.contains("lib.rs: check_crate!() is missing"),
        "{output}"
    );
}

/// Убрать вызов — ослабить правила: проверка по диапазону называет член и корень, как для
/// проекта прежней формы. Вызов с префиксом `dacc::` и строка `include!` рядом поиску не мешают.
#[test]
fn a_removed_facade_call_is_a_loosening() {
    let repo = sample_repo("facade-loosen");
    let base = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let root = "examples/frozen-facade/lib.rs";
    let text = std::fs::read_to_string(repo.path(root)).expect("корень члена");
    repo.write(root, &text.replace("dacc::check_crate!();\n", ""));
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[FEAT](cli): убран вызов\n\nDacc-Work: w-facade-divergence",
    ]);
    let run = repo.tool(&["msg-check", "--range", &format!("{base}..HEAD")]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert!(
        run.output().contains(
            "check_crate!( removed: examples/frozen-facade/lib.rs (member frozen-facade)"
        ),
        "{}",
        run.output()
    );
}
