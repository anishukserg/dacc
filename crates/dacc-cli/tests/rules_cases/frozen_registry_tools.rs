//! Образец реестра читает настоящий инструмент (ADR-2026-076, работа
//! w-records-frozen-form): образец копируется во временный репозиторий, и
//! читающие команды — status, ls, show, refs, work state, map, rules, where —
//! отвечают без отказа и видят записи всех видов, включая запись с секцией
//! после `;`. Проекции (`workspace.tsv`, `dacc.rules`, `dacc.allow`) инструмент
//! порождает сам: это его вывод, а не часть замороженной формы.
//!
//! Чего тест не доказывает: что записи образца собирает компилятор (это делает
//! калитка) и что команды записи, а не чтения, принимают образец.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;
use crate::frozen_tools_support;

use common::frozen::REGISTRY;
use common::TempRepo;
use frozen_tools_support::Case;

/// Что `ls <вид>` обязан перечислить: идентификаторы записей образца.
const KINDS: [(&str, &[&str]); 16] = [
    ("thrust", &["t-frozen"]),
    ("slice", &["s-frozen-done", "s-frozen-open"]),
    (
        "work",
        &[
            "w-frozen-decision",
            "w-frozen-defect",
            "w-frozen-divergence",
            "w-frozen-inquiry-adr",
            "w-frozen-inquiry-measurement",
            "w-frozen-inquiry-rfc",
            "w-frozen-obligation",
            "w-frozen-request",
            "w-frozen-retire",
            "w-frozen-spec",
            "w-frozen-toil",
        ],
    ),
    (
        "adr",
        &[
            "adr-2026-001",
            "adr-2026-002",
            "adr-2026-003",
            "adr-2026-004",
            "adr-2026-005",
            "adr-2026-006",
        ],
    ),
    ("rfc", &["rfc-2026-001", "rfc-2026-002"]),
    (
        "obligation",
        &["o-frozen-decision", "o-frozen-self", "o-frozen-spec"],
    ),
    ("limitation", &["l-frozen"]),
    ("upgrade", &["u-frozen"]),
    (
        "invariant",
        &[
            "i-frozen-adversarial",
            "i-frozen-claimed",
            "i-frozen-planned",
            "i-frozen-unrepresentable",
        ],
    ),
    ("review", &["v-frozen-outside", "v-frozen-profile"]),
    ("guarantee", &["g-frozen"]),
    ("level", &["level-frozen-core", "level-frozen-docs"]),
    ("admission", &["a-frozen-agent", "a-frozen-human"]),
    ("component", &["c-frozen-registry"]),
    (
        "intake",
        &[
            "i-frozen-answered-adr",
            "i-frozen-answered-invariant",
            "i-frozen-answered-rfc",
            "i-frozen-observation",
            "i-frozen-open",
            "i-frozen-proposal",
            "i-frozen-question",
            "i-frozen-rejected",
            "i-frozen-request",
        ],
    ),
    ("rule", &["r-frozen-lines", "r-frozen-no-part-files"]),
];

const REGISTRY_CASE: Case = Case {
    sample: REGISTRY,
    tag: "frozen",
    in_flight: "w-frozen-divergence",
    kinds: &KINDS,
    adr_line: "adr-2026-006  Active  ",
    adr_whole: false,
    landed: &["w-frozen-decision", "w-frozen-defect", "w-frozen-toil"],
    not_landed: "w-frozen-request",
    show_work: "w-frozen-decision",
    show_contains: &["WorkOrigin::Decision(crate::adr::adr_2026_001)"],
    show_adr_with_section: "adr-2026-006",
    refs_links: &[
        "work w-frozen-decision",
        "obligation o-frozen-decision",
        "specification rfc-2026-001",
        "intake i-frozen-question",
        "rule r-frozen-lines",
    ],
    states: &[
        ("w-frozen-decision", "landed"),
        ("w-frozen-spec", "landed from history"),
        ("w-frozen-defect", "landed"),
        ("w-frozen-retire", "abandoned"),
        ("w-frozen-toil", "landed"),
        ("w-frozen-divergence", "started"),
        ("w-frozen-request", "planned"),
    ],
    closed_slice: "s-frozen-done",
    map_counters: &["works: 11", "decisions: 6", "specifications: 2"],
    map_json_contains: &["\"id\": \"w-frozen-divergence\""],
    place_file: "examples/frozen-registry/markup.rs",
    place_contains: &["frozen-attack", "adr-2026-001", "c-frozen-registry"],
};

fn sample_repo(name: &str) -> TempRepo {
    REGISTRY.repo(name)
}

/// Положение одним вызовом: работа в полёте названа, устаревшего нет, правила
/// образца проходят, срок заявок не истёк.
#[test]
fn status_answers_and_names_the_work_in_flight() {
    frozen_tools_support::status(&REGISTRY_CASE);
}

/// Каждый вид записи виден в перечне, а статусы читаются из значений полей,
/// включая запись с секцией после `;`: её статус стоит последним перед `;`.
#[test]
fn ls_lists_the_records_of_every_kind() {
    frozen_tools_support::ls(&REGISTRY_CASE);
}

/// Срез в перечне носит состояние из свёртки журнала, как `map` (работа
/// w-1-1-0-slice-state): закрытый называется closed, открытый — open, и
/// фильтр `--status` отбирает оба состояния. До правки срезам отвечал `-` и
/// `ls slice --status closed` говорил no records при закрытом срезе.
#[test]
fn ls_names_the_slice_state_from_the_journal_fold() {
    let repo = sample_repo("frozen-ls-slice");
    let run = repo.tool(&["ls", "slice"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(
        run.stdout,
        "s-frozen-done  closed  Закрытый срез образца\n\
         s-frozen-open  open  Открытый срез образца\n"
    );
    let closed = repo.tool(&["ls", "slice", "--status", "closed"]);
    assert_eq!(closed.code, 0, "{}", closed.output());
    assert_eq!(
        closed.stdout,
        "s-frozen-done  closed  Закрытый срез образца\n"
    );
    let open = repo.tool(&["ls", "slice", "--status", "open"]);
    assert_eq!(open.code, 0, "{}", open.output());
    assert_eq!(open.stdout, "s-frozen-open  open  Открытый срез образца\n");
}

/// Статус в перечне — имя внешнего варианта значения поля `status` одной
/// строкой (работа w-ls-status-value): `SupersededBy(crate::adr::x)` — это
/// `SupersededBy`, многострочный `Claimed { … }` — `Claimed`, а
/// `Enforced(Enforced::Unrepresentable)` — `Enforced`, вложенный вариант не
/// называется. Текст, JSON и отбор `--status` читают одно и то же имя.
#[test]
fn ls_names_the_status_variant_of_adr_and_invariant() {
    let repo = sample_repo("frozen-ls-status");
    let adr = [
        ("adr-2026-001", "Active", "Решение образца"),
        ("adr-2026-002", "SupersededBy", "Замещённое решение образца"),
        ("adr-2026-003", "Active", "Ломающее решение образца"),
        ("adr-2026-004", "Draft", "Черновик решения образца"),
        ("adr-2026-005", "Deprecated", "Устаревшее решение образца"),
        (
            "adr-2026-006",
            "Active",
            "Решение образца с секцией необязательных полей",
        ),
    ];
    let invariant = [
        (
            "i-frozen-adversarial",
            "Enforced",
            "Обход опробован атакующим тестом.",
        ),
        ("i-frozen-claimed", "Claimed", "Код и тесты есть."),
        ("i-frozen-planned", "Planned", "Решено, не построено."),
        (
            "i-frozen-unrepresentable",
            "Enforced",
            "Нарушение невыразимо типами.",
        ),
    ];
    let text = |rows: &[(&str, &str, &str)]| -> String {
        let mut out = String::new();
        for &(id, status, title) in rows {
            out.extend([id, "  ", status, "  ", title, "\n"]);
        }
        out
    };
    // Вид в JSON называется по реестру: каталог `adr` — вид `decision`.
    let json = |kind: &str, rows: &[(&str, &str, &str)]| -> String {
        let records: Vec<String> = rows
            .iter()
            .map(|(id, status, title)| {
                format!("{{\"id\": \"{id}\", \"status\": \"{status}\", \"title\": \"{title}\"}}")
            })
            .collect();
        format!(
            "{{\"schema\": \"dacc-ls\", \"kind\": \"{kind}\", \"records\": [{}], \"shown\": {n}, \
             \"total\": {n}, \"truncated\": false}}\n",
            records.join(", "),
            n = rows.len()
        )
    };
    for (kind, json_kind, rows) in [
        ("adr", "decision", &adr[..]),
        ("invariant", "invariant", &invariant[..]),
    ] {
        let run = repo.tool(&["ls", kind]);
        assert_eq!(run.code, 0, "ls {kind}: {}", run.output());
        assert_eq!(run.stdout, text(rows), "ls {kind}");
        let run = repo.tool(&["ls", kind, "--format", "json"]);
        assert_eq!(run.code, 0, "ls {kind} json: {}", run.output());
        assert_eq!(
            run.stdout.trim_end(),
            json(json_kind, rows).trim_end(),
            "ls {kind} --format json"
        );
    }

    let select = |kind: &str, status: &str, rows: &[(&str, &str, &str)]| {
        let run = repo.tool(&["ls", kind, "--status", status]);
        assert_eq!(run.code, 0, "ls {kind} --status {status}: {}", run.output());
        assert_eq!(run.stdout, text(rows), "ls {kind} --status {status}");
    };
    select("adr", "SupersededBy", &adr[1..2]);
    select("adr", "supersededby", &adr[1..2]);
    select("adr", "Active", &[adr[0], adr[2], adr[5]]);
    select("invariant", "Enforced", &[invariant[0], invariant[3]]);
    select("invariant", "enforced", &[invariant[0], invariant[3]]);
    select("invariant", "Claimed", &invariant[1..2]);
    // Вложенный вариант статусом не служит.
    let nested = repo.tool(&["ls", "invariant", "--status", "Unrepresentable"]);
    assert_eq!(nested.code, 0, "{}", nested.output());
    assert_eq!(nested.stdout, "no records of kind invariant\n");
}

/// Запись показывается текстом, а связи входят и выходят: решение читают
/// работа, обязательство, спецификация, заявка и правила.
#[test]
fn show_and_refs_see_the_records_and_their_links() {
    frozen_tools_support::show_and_refs(&REGISTRY_CASE);
}

/// Состояние работ — свёртка журнала образца: все виды событий дают все
/// состояния, повтор начала снят отменой, срез закрыт.
#[test]
fn work_state_and_map_fold_the_journal() {
    frozen_tools_support::work_state_and_map(&REGISTRY_CASE);
}

/// Правила образца судит инструмент, место в коде отвечает по разметке.
#[test]
fn rules_and_where_answer_on_the_sample() {
    frozen_tools_support::rules_and_where(&REGISTRY_CASE);
}
