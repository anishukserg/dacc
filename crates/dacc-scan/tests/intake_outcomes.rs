//! Исходы заявки `Answered` и `Noted` (решение 69, работа w-intake-outcomes).
//! Фикстура — настоящий крейт реестра с build.rs, вызывающим `emit_registry`:
//! ссылки на решение, спецификацию и инвариант — порождённые сканом пути, а
//! `Noted` у заявки не вида Observation не собирается.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 12 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ADR: &str = r#"
use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::{Breaking, DocStatus};

dacc_knowledge::adr!(
    title: "Прямая передача плана",
    status: DocStatus::Active,
    introduces_norm: false,
    channel: channel::Public,
    subsystems: &[taxon!(Subsystem, Core)],
    context: r"Контекст.",
    decision: r"Решение.",
    trade_offs: &["Плюс: проверка", "Минус: цена"],
    constraints: &["Запрещено нарушать."],
    authors: nonempty_str!["Анищук Сергей"],
    decided_at: dacc_core::date!(2026, 9, 8),
    breaking: Breaking::No,
    code_refs: &[],
    related_rfcs: &[],
);
"#;

const RFC: &str = r#"
use crate::taxonomy::{channel, Subsystem};
use dacc_core::{nonempty_str, taxon};
use dacc_knowledge::DocStatus;

dacc_knowledge::rfc!(
    title: "Слой знания",
    status: DocStatus::Active,
    introduces_norm: false,
    channel: channel::Public,
    target: &[taxon!(Subsystem, Core)],
    goal: r"Цель.",
    input_contract: r"Вход.",
    output_contract: r"Выход.",
    invariants: nonempty_str!["Инвариант."],
    authors: nonempty_str!["Анищук Сергей"],
    decided_at: dacc_core::date!(2026, 9, 8),
    decided_by: &[crate::adr::adr_direct_plan],
);
"#;

const INVARIANT: &str = "use dacc_core::NonEmptyStr;\n\
    use dacc_knowledge::InvariantStatus;\n\
    dacc_knowledge::invariant!(\"i-held\",\n    specification: crate::rfc::rfc_x,\n    \
    status: InvariantStatus::Planned,\n    statement: NonEmptyStr::new(\"Инвариант держится\"),\n    \
    rationale: \"Обоснование\",\n    enforced_by: &[],\n    tests: &[],\n);\n";

const ADMISSION: &str = "use dacc_core::NonEmptyStr;\n\
    use dacc_work::{Identity, Rights};\n\
    dacc_work::admission!(\"a-maintainer\",\n    \
    identity: Identity::Human { name: NonEmptyStr::new(\"Сопровождающий\") },\n    \
    rights: Rights { authorship: true, landing: true, irreversible: true, loosen: true },\n);\n";

const THRUST: &str = "use dacc_core::NonEmptyStr;\n\
    dacc_work::thrust!(\"t-x\", title: NonEmptyStr::new(\"Направление\"), outcome: NonEmptyStr::new(\"Исход\"),);\n";

const SLICE: &str = "use dacc_core::{BlastRadius, NonEmptyStr};\n\
    dacc_work::slice!(\"s-x\", title: NonEmptyStr::new(\"Срез\"), thrust: crate::thrust::t_x,\n\
    outcome: NonEmptyStr::new(\"Исход\"), specification: crate::rfc::rfc_x, max_radius: BlastRadius::Crate,);\n";

const WORK: &str = "use crate::taxonomy::Subsystem;\n\
    use dacc_core::{taxon, BlastRadius, NonEmptyStr};\n\
    use dacc_work::WorkOrigin;\n\
    dacc_work::work!(\"w-x\", title: NonEmptyStr::new(\"Работа\"), slice: crate::slice::s_x,\n\
    origin: WorkOrigin::Decision(crate::adr::adr_direct_plan), taxon: taxon!(Subsystem, Core),\n\
    radius: BlastRadius::Crate, outcome: NonEmptyStr::new(\"Исход\"),);\n";

/// Журнал нужен непустой: одно событие о работе плана.
const JOURNAL: &str =
    "[[events]]\nevent = \"started\"\nwork = \"w-x\"\nat = \"2026-10-09T10:00:00Z\"\n";

/// Запись заявки вида `kind` с исходом `outcome`.
fn record(id: &str, kind: &str, outcome: &str) -> String {
    format!(
        "use dacc_core::{{date, NonEmptyStr}};\nuse dacc_work::{{IntakeKind, IntakeOutcome, KnowledgeRef}};\n\
         dacc_work::intake!(\"{id}\",\n    title: NonEmptyStr::new(\"Вопрос\"),\n    \
         kind: IntakeKind::{kind},\n    source: NonEmptyStr::new(\"пилот\"),\n    \
         owner: crate::admission::a_maintainer,\n    opened: date!(2026, 10, 1),\n    \
         due: date!(2026, 10, 15),\n    outcome: {outcome},\n);\n"
    )
}

/// Корень фикстуры: реестр `registry/` с заявками `intakes` (файл и текст).
fn fixture(tag: &str, intakes: &[(&str, String)]) -> PathBuf {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("корень репозитория");
    let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-intake-outcomes")
        .join(format!("{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let registry = root.join("registry");
    for dir in [
        "obligation",
        "limitation",
        "upgrade",
        "review",
        "guarantee",
        "level",
    ] {
        fs::create_dir_all(registry.join(dir)).expect("каталог создан");
    }
    for (path, text) in [
        ("adr/adr-direct-plan.rs", ADR),
        ("rfc/rfc-x.rs", RFC),
        ("invariant/i-held.rs", INVARIANT),
        ("admission/a-maintainer.rs", ADMISSION),
        ("thrust/t-x.rs", THRUST),
        ("slice/s-x.rs", SLICE),
        ("work/w-x.rs", WORK),
        ("journal.toml", JOURNAL),
    ] {
        let target = registry.join(path);
        fs::create_dir_all(target.parent().expect("каталог файла")).expect("каталог создан");
        fs::write(target, text).expect("запись создана");
    }
    for (name, text) in intakes {
        let target = registry.join("intake").join(name);
        fs::create_dir_all(target.parent().expect("каталог файла")).expect("каталог создан");
        fs::write(target, text).expect("заявка записана");
    }
    fs::write(
        registry.join("taxonomy.rs"),
        "dacc_core::declare_channels! { Public }\n\
         dacc_core::declare_taxonomy! { Subsystem => [Core], Team => [Core] }\n",
    )
    .expect("таксономия записана");
    fs::write(
        registry.join("Cargo.toml"),
        format!(
            "[package]\nname = \"fixture-registry\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\
             build = \"build.rs\"\n\n[lib]\npath = \"lib.rs\"\n\n[workspace]\n\n[dependencies]\n\
             dacc-core = {{ path = {core} }}\ndacc-knowledge = {{ path = {knowledge} }}\n\
             dacc-work = {{ path = {work} }}\ndacc-rules = {{ path = {rules} }}\n\
             chrono = {{ version = \"0.4.32\", default-features = false, features = [\"std\"] }}\n\n[build-dependencies]\ndacc-scan = {{ path = {scan} }}\n",
            core = toml_path(&repo.join("crates/dacc-core")),
            knowledge = toml_path(&repo.join("crates/dacc-knowledge")),
            work = toml_path(&repo.join("crates/dacc-work")),
            rules = toml_path(&repo.join("crates/dacc-rules")),
            scan = toml_path(&repo.join("crates/dacc-scan")),
        ),
    )
    .expect("манифест записан");
    // Версии зависимостей те же, что у репозитория: сборка идёт без сети.
    fs::copy(repo.join("Cargo.lock"), registry.join("Cargo.lock")).expect("Cargo.lock скопирован");
    fs::write(
        registry.join("build.rs"),
        "use std::{env, path::PathBuf};\n\
         fn main() {\n\
         \x20   let manifest = PathBuf::from(env::var(\"CARGO_MANIFEST_DIR\").unwrap());\n\
         \x20   let out = PathBuf::from(env::var(\"OUT_DIR\").unwrap());\n\
         \x20   if let Err(error) = dacc_scan::emit_registry(&manifest, &[], &out) {\n\
         \x20       println!(\"cargo::error=dacc: {error}\");\n\
         \x20       std::process::exit(1);\n\
         \x20   }\n\
         }\n",
    )
    .expect("build.rs записан");
    let mut includes = String::new();
    for name in [
        "adr",
        "rfc",
        "derived",
        "plan",
        "journal",
        "commit",
        "debt",
        "workspace",
    ] {
        includes.extend([
            "include!(concat!(env!(\"OUT_DIR\"), \"/",
            name,
            ".rs\"));\n",
        ]);
    }
    fs::write(
        registry.join("lib.rs"),
        format!("#![allow(warnings)]\npub mod taxonomy;\n{includes}"),
    )
    .expect("lib.rs записан");
    root
}

/// `cargo build` фикстуры без сети. Переменные родительского cargo не утекают
/// (см. `anchor_rerun`); каталог сборки общий у всех фикстур файла, чтобы
/// зависимости собирались один раз.
fn cargo_build(root: &Path) -> Output {
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy();
        let leaked = name.starts_with("GIT_")
            || name.starts_with("CARGO_PKG_")
            || name.starts_with("CARGO_BIN_")
            || name.starts_with("CARGO_MANIFEST_")
            || name.starts_with("CARGO_ENCODED_")
            || matches!(
                name.as_ref(),
                "CARGO_CRATE_NAME"
                    | "CARGO_PRIMARY_PACKAGE"
                    | "CARGO_TARGET_TMPDIR"
                    | "CARGO_TARGET_DIR"
                    | "CARGO_MAKEFLAGS"
                    | "RUSTFLAGS"
                    | "RUSTDOCFLAGS"
                    | "RUSTC_WORKSPACE_WRAPPER"
            );
        if leaked {
            command.env_remove(key);
        }
    }
    let shared = Path::new(env!("CARGO_TARGET_TMPDIR")).join("dacc-scan-intake-outcomes-target");
    command
        .current_dir(root.join("registry"))
        .env("CARGO_TARGET_DIR", shared)
        // Пустое значение перекрывает и обёртку из .cargo/config.toml дерева: каталог сборки
        // может лежать внутри дерева.
        .env("RUSTC_WORKSPACE_WRAPPER", "")
        .args(["build", "--offline", "--color", "never"])
        .output()
        .expect("cargo не запустился")
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

const BY_ADR: &str =
    "IntakeOutcome::Answered { by: KnowledgeRef::Adr(crate::adr::adr_direct_plan) }";
const BY_RFC: &str = "IntakeOutcome::Answered { by: KnowledgeRef::Rfc(crate::rfc::rfc_x) }";
const BY_INVARIANT: &str =
    "IntakeOutcome::Answered { by: KnowledgeRef::Invariant(crate::invariant::i_held) }";
const NOTED: &str = "IntakeOutcome::Noted { reason: NonEmptyStr::new(\"действий не нужно\") }";

/// Красный до работы: исходов не было, и запись с ними не собиралась. Ответ
/// решением, спецификацией и инвариантом — порождённые сканом пути; принято к
/// сведению — наблюдение.
#[test]
fn answered_by_each_kind_of_record_and_noted_observation_build() {
    let root = fixture(
        "builds",
        &[
            ("i-by-adr.rs", record("i-by-adr", "Request", BY_ADR)),
            ("i-by-rfc.rs", record("i-by-rfc", "Question", BY_RFC)),
            (
                "i-by-invariant.rs",
                record("i-by-invariant", "Observation", BY_INVARIANT),
            ),
            ("i-seen.rs", record("i-seen", "Observation", NOTED)),
        ],
    );
    let built = cargo_build(&root);
    assert!(
        built.status.success(),
        "реестр с исходами не собрался:\n{}",
        stderr(&built)
    );
}

/// `Noted` допустим только у наблюдения: у запроса и вопроса реестр не
/// собирается, и сообщение называет исход (предложение — в атаках `dacc-work`).
#[test]
fn noted_on_any_other_kind_breaks_the_registry_build() {
    for kind in ["Request", "Question"] {
        let root = fixture(
            &format!("noted-{kind}"),
            &[("i-seen.rs", record("i-seen", kind, NOTED))],
        );
        let built = cargo_build(&root);
        assert!(!built.status.success(), "{kind}: реестр с Noted собрался");
        let text = stderr(&built);
        assert!(
            text.contains("E0080") && text.contains("Noted") && text.contains("Observation"),
            "{kind}: сообщение не называет исход и вид:\n{text}"
        );
    }
}

/// Ответ несуществующей записью не собирается: путь к константе не
/// резолвится, и сообщение называет её.
#[test]
fn answered_by_a_missing_record_breaks_the_registry_build() {
    for (case, outcome) in [
        (
            "adr",
            "IntakeOutcome::Answered { by: KnowledgeRef::Adr(crate::adr::adr_missing) }",
        ),
        (
            "rfc",
            "IntakeOutcome::Answered { by: KnowledgeRef::Rfc(crate::rfc::rfc_missing) }",
        ),
        (
            "invariant",
            "IntakeOutcome::Answered { by: KnowledgeRef::Invariant(crate::invariant::i_missing) }",
        ),
    ] {
        let root = fixture(
            &format!("missing-{case}"),
            &[("i-ask.rs", record("i-ask", "Question", outcome))],
        );
        let built = cargo_build(&root);
        assert!(
            !built.status.success(),
            "{case}: реестр с чужой ссылкой собрался"
        );
        let text = stderr(&built);
        assert!(
            text.contains("E0425") && text.contains("missing"),
            "{case}: сообщение не называет ссылку:\n{text}"
        );
    }
}

/// Путь как строка TOML в кавычках: обратная косая и кавычка экранированы, остальное дословно.
fn toml_path(path: &Path) -> String {
    let text = path.display().to_string();
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}
