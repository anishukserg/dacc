//! Образец реестра читает настоящий инструмент (ADR-2026-076, работа
//! w-records-frozen-form): образец копируется во временный репозиторий, и
//! читающие команды — status, ls, show, refs, work state, map, rules, where —
//! отвечают без отказа и видят записи всех видов, включая запись с секцией
//! после `;`. Проекции (`workspace.tsv`, `dacc.rules`, `dacc.allow`) инструмент
//! порождает сам: это его вывод, а не часть замороженной формы.
//!
//! Чего тест не доказывает: что записи образца собирает компилятор (это делает
//! калитка) и что команды записи, а не чтения, принимают образец.

mod common;

use common::frozen::copy_sample;
use common::TempRepo;

/// Корень рабочего пространства временного репозитория: единственный член —
/// образец, как в рабочем пространстве DACC, но без его крейтов.
const ROOT_MANIFEST: &str = "[workspace]\nresolver = \"2\"\nmembers = [\"examples/frozen-registry\"]\n\n\
[workspace.package]\nversion = \"1.0.0\"\nedition = \"2021\"\nrust-version = \"1.99.1\"\nlicense = \"Apache-2.0\"\n\n\
[workspace.dependencies]\ndacc-core = \"1.0.0\"\ndacc-derive = \"1.0.0\"\ndacc-knowledge = \"1.0.0\"\n\
dacc-rules = \"1.0.0\"\ndacc-rules-macro = \"1.0.0\"\ndacc-scan = \"1.0.0\"\ndacc-work = \"1.0.0\"\nchrono = \"0.4.32\"\n";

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

/// Репозиторий с образцом как реестром проекта: корень, настройка `doc`, снимок
/// и проекции, порождённые самим инструментом, и один коммит.
fn sample_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    copy_sample(&repo.path("examples/frozen-registry"));
    repo.write("Cargo.toml", ROOT_MANIFEST);
    repo.write("dacc.toml", "doc = \"examples/frozen-registry\"\n");
    for command in [["emit", "workspace"], ["emit", "rules"]] {
        let run = repo.tool(&command);
        assert_eq!(run.code, 0, "{command:?}: {}", run.output());
    }
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "[CHORE](cli): образец реестра"]);
    repo
}

fn listed(stdout: &str, id: &str) -> bool {
    stdout.lines().any(|line| line.starts_with(id))
}

/// Положение одним вызовом: работа в полёте названа, устаревшего нет, правила
/// образца проходят, срок заявок не истёк.
#[test]
fn status_answers_and_names_the_work_in_flight() {
    let repo = sample_repo("frozen-status");
    let run = repo.tool(&["status"]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(run.verdict().starts_with("STATUS OK"), "{}", run.output());
    assert!(
        run.stdout.contains("w-frozen-divergence"),
        "{}",
        run.output()
    );
    assert!(run.stdout.contains("stale: none"), "{}", run.output());
    assert!(run.stdout.contains("rules: ok"), "{}", run.output());
    assert!(run.stdout.contains("intakes: none"), "{}", run.output());

    let json = repo.tool(&["status", "--format", "json"]);
    assert_eq!(json.code, 0, "{}", json.output());
    assert!(
        json.stdout.contains("w-frozen-divergence"),
        "{}",
        json.output()
    );
}

/// Каждый вид записи виден в перечне, а статусы читаются из значений полей,
/// включая запись с секцией после `;`: её статус стоит последним перед `;`.
#[test]
fn ls_lists_the_records_of_every_kind() {
    let repo = sample_repo("frozen-ls");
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
    assert!(
        adr.stdout
            .lines()
            .any(|line| line.starts_with("adr-2026-006  Active  ")),
        "статус записи с `;`: {}",
        adr.output()
    );
    let landed = repo.tool(&["ls", "work", "--status", "landed"]);
    assert_eq!(landed.code, 0, "{}", landed.output());
    for id in ["w-frozen-decision", "w-frozen-defect", "w-frozen-toil"] {
        assert!(listed(&landed.stdout, id), "{}", landed.output());
    }
    assert!(
        !listed(&landed.stdout, "w-frozen-request"),
        "{}",
        landed.output()
    );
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
        rows.iter()
            .map(|(id, status, title)| format!("{id}  {status}  {title}\n"))
            .collect()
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
    let repo = sample_repo("frozen-show");
    let show = repo.tool(&["show", "w-frozen-decision"]);
    assert_eq!(show.code, 0, "{}", show.output());
    assert!(
        show.stdout
            .contains("WorkOrigin::Decision(crate::adr::adr_2026_001)"),
        "{}",
        show.output()
    );
    let semicolon = repo.tool(&["show", "adr-2026-006"]);
    assert_eq!(semicolon.code, 0, "{}", semicolon.output());
    assert!(
        semicolon.stdout.contains("status: DocStatus::Active;"),
        "{}",
        semicolon.output()
    );

    let refs = repo.tool(&["refs", "adr-2026-001"]);
    assert_eq!(refs.code, 0, "{}", refs.output());
    for linked in [
        "work w-frozen-decision",
        "obligation o-frozen-decision",
        "specification rfc-2026-001",
        "intake i-frozen-question",
        "rule r-frozen-lines",
    ] {
        assert!(refs.stdout.contains(linked), "{linked}: {}", refs.output());
    }
}

/// Состояние работ — свёртка журнала образца: все виды событий дают все
/// состояния, повтор начала снят отменой, срез закрыт.
#[test]
fn work_state_and_map_fold_the_journal() {
    let repo = sample_repo("frozen-state");
    let states = repo.tool(&["work", "state"]);
    assert_eq!(states.code, 0, "{}", states.output());
    for (id, state) in [
        ("w-frozen-decision", "landed"),
        ("w-frozen-spec", "landed from history"),
        ("w-frozen-defect", "landed"),
        ("w-frozen-retire", "abandoned"),
        ("w-frozen-toil", "landed"),
        ("w-frozen-divergence", "started"),
        ("w-frozen-request", "planned"),
    ] {
        let prefix = format!("{id}  {state}");
        assert!(
            states.stdout.lines().any(|line| line.starts_with(&prefix)),
            "{prefix}: {}",
            states.output()
        );
    }
    assert!(
        states.stdout.contains("closed slices: s-frozen-done"),
        "{}",
        states.output()
    );

    let map = repo.tool(&["map"]);
    assert_eq!(map.code, 0, "{}", map.output());
    assert!(map.stdout.contains("works: 11"), "{}", map.output());
    assert!(map.stdout.contains("decisions: 6"), "{}", map.output());
    assert!(map.stdout.contains("specifications: 2"), "{}", map.output());
    let json = repo.tool(&["map", "--format", "json"]);
    assert_eq!(json.code, 0, "{}", json.output());
    assert!(
        json.stdout.contains("\"id\": \"w-frozen-divergence\""),
        "{}",
        json.output()
    );
}

/// Правила образца судит инструмент, место в коде отвечает по разметке.
#[test]
fn rules_and_where_answer_on_the_sample() {
    let repo = sample_repo("frozen-rules");
    let rules = repo.tool(&["rules"]);
    assert_eq!(rules.code, 0, "{}", rules.output());
    assert!(
        rules.verdict().starts_with("RULES OK"),
        "{}",
        rules.output()
    );

    let place = repo.tool(&["where", "--file", "examples/frozen-registry/markup.rs"]);
    assert_eq!(place.code, 0, "{}", place.output());
    assert!(place.stdout.contains("frozen-attack"), "{}", place.output());
    assert!(place.stdout.contains("adr-2026-001"), "{}", place.output());
    assert!(
        place.stdout.contains("c-frozen-registry"),
        "{}",
        place.output()
    );
}
