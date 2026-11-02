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

mod common;

use common::frozen::{listed, FACADE};
use common::TempRepo;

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

fn sample_repo(name: &str) -> TempRepo {
    FACADE.repo(name)
}

/// Положение одним вызовом: работа в полёте названа, устаревшего нет, правила образца проходят.
#[test]
fn status_answers_and_names_the_work_in_flight() {
    let repo = sample_repo("facade-status");
    let run = repo.tool(&["status"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("STATUS OK"), "{}", run.output());
    assert!(
        run.stdout.contains("w-facade-divergence"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("stale: none"), "{}", run.output());
    assert!(run.stdout.contains("rules: ok"), "{}", run.output());
    assert!(run.stdout.contains("intakes: none"), "{}", run.output());

    let json = repo.tool(&["status", "--format", "json"]);
    assert_eq!(json.code, 0, "{}", json.output());
    assert!(
        json.stdout.contains("w-facade-divergence"),
        "{}",
        json.output()
    );
}

/// Каждый вид записи виден в перечне, а статус записи с секцией после `;` читается из значения
/// поля: он стоит последним перед `;`.
#[test]
fn ls_lists_the_records_of_every_kind() {
    let repo = sample_repo("facade-ls");
    for (kind, ids) in KINDS {
        let run = repo.tool(&["ls", kind]);
        assert_eq!(run.code, 0, "ls {kind}: {}", run.output());
        for id in ids {
            assert!(
                listed(&run.stdout, id),
                "ls {kind} без {id}: {}",
                run.output()
            );
        }
    }
    let adr = repo.tool(&["ls", "adr"]);
    assert_eq!(
        adr.stdout,
        "adr-2026-001  Active  Решение образца фасада\n",
        "статус записи с `;`: {}",
        adr.output()
    );
    let landed = repo.tool(&["ls", "work", "--status", "landed"]);
    assert_eq!(landed.code, 0, "{}", landed.output());
    assert!(
        listed(&landed.stdout, "w-facade-decision"),
        "{}",
        landed.output()
    );
    assert!(
        listed(&landed.stdout, "w-facade-obligation"),
        "{}",
        landed.output()
    );
    assert!(
        !listed(&landed.stdout, "w-facade-divergence"),
        "{}",
        landed.output()
    );
}

/// Запись показывается текстом в том виде, как она написана через фасад, а связи входят и
/// выходят: решение читают работа, спецификация, заявка и правило.
#[test]
fn show_and_refs_see_the_records_and_their_links() {
    let repo = sample_repo("facade-show");
    let show = repo.tool(&["show", "w-facade-decision"]);
    assert_eq!(show.code, 0, "{}", show.output());
    assert!(
        show.stdout.contains("dacc::work!(\"w-facade-decision\""),
        "{}",
        show.output()
    );
    assert!(
        show.stdout
            .contains("WorkOrigin::Decision(crate::adr::adr_2026_001)"),
        "{}",
        show.output()
    );
    let semicolon = repo.tool(&["show", "adr-2026-001"]);
    assert_eq!(semicolon.code, 0, "{}", semicolon.output());
    assert!(
        semicolon.stdout.contains("status: DocStatus::Active;"),
        "{}",
        semicolon.output()
    );

    let refs = repo.tool(&["refs", "adr-2026-001"]);
    assert_eq!(refs.code, 0, "{}", refs.output());
    for linked in [
        "work w-facade-decision",
        "specification rfc-2026-001",
        "intake i-facade-answered",
        "rule r-facade-lines",
    ] {
        assert!(refs.stdout.contains(linked), "{linked}: {}", refs.output());
    }
}

/// Состояние работ — свёртка журнала образца: приземлённая, начатая, срез закрыт.
#[test]
fn work_state_and_map_fold_the_journal() {
    let repo = sample_repo("facade-state");
    let states = repo.tool(&["work", "state"]);
    assert_eq!(states.code, 0, "{}", states.output());
    for (id, state) in [
        ("w-facade-decision", "landed"),
        ("w-facade-obligation", "landed"),
        ("w-facade-divergence", "started"),
    ] {
        let prefix = format!("{id}  {state}");
        assert!(
            states.stdout.lines().any(|line| line.starts_with(&prefix)),
            "{prefix}: {}",
            states.output()
        );
    }
    assert!(
        states.stdout.contains("closed slices: s-facade-done"),
        "{}",
        states.output()
    );

    let map = repo.tool(&["map"]);
    assert_eq!(map.code, 0, "{}", map.output());
    assert!(map.stdout.contains("works: 3"), "{}", map.output());
    assert!(map.stdout.contains("decisions: 1"), "{}", map.output());
    assert!(map.stdout.contains("specifications: 1"), "{}", map.output());
}

/// Правила образца судит инструмент, место в коде отвечает по разметке `dacc::doc_anchor` и
/// `dacc::governed_by`: якорь назван, решение и компонент названы.
#[test]
fn rules_and_where_answer_on_the_sample() {
    let repo = sample_repo("facade-rules");
    let rules = repo.tool(&["rules"]);
    assert_eq!(rules.code, 0, "{}", rules.output());
    assert!(
        rules.verdict().starts_with("RULES OK"),
        "{}",
        rules.output()
    );

    let place = repo.tool(&["where", "--file", "examples/frozen-facade/markup.rs"]);
    assert_eq!(place.code, 0, "{}", place.output());
    assert!(place.stdout.contains("facade-attack"), "{}", place.output());
    assert!(place.stdout.contains("adr-2026-001"), "{}", place.output());
    assert!(
        place.stdout.contains("c-frozen-facade"),
        "{}",
        place.output()
    );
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
