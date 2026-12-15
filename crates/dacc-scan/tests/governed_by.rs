//! Маркер `#[governed_by("adr-…")]` (решение 56, работа w-governed-by): код
//! называет решение строкой, а скан сверяет её с реестром решений. Фикстура —
//! каталог реестра с записями `adr/` и отдельный каталог исходников; сборка
//! крейта не нужна: проверяет сама точка входа скана.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 5 мест на 2026-12-15")]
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

const ACTIVE: &str = "dacc_knowledge::adr!(status: DocStatus::Active,);\n";
const SUPERSEDED: &str =
    "dacc_knowledge::adr!(status: DocStatus::SupersededBy(crate::adr::adr_2026_003),);\n";

/// Реестр с тремя решениями: действующее 001, заменённое 002 и его замена 003.
struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn new(tag: &str, source: &str) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("dacc-scan-governed")
            .join(format!("{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("registry/adr")).expect("каталог реестра создан");
        fs::create_dir_all(root.join("src")).expect("каталог исходников создан");
        fs::create_dir_all(root.join("out")).expect("каталог вывода создан");
        for (slug, text) in [
            ("adr-2026-001", ACTIVE),
            ("adr-2026-002", SUPERSEDED),
            ("adr-2026-003", ACTIVE),
        ] {
            fs::write(root.join(format!("registry/adr/{slug}.rs")), text).expect("запись создана");
        }
        fs::write(root.join("src/lib.rs"), source).expect("исходник записан");
        Self { root }
    }

    fn registry(&self) -> PathBuf {
        self.root.join("registry")
    }

    fn src(&self) -> PathBuf {
        self.root.join("src")
    }

    fn out(&self) -> PathBuf {
        self.root.join("out")
    }

    fn emit(&self) -> Result<(), dacc_scan::ScanError> {
        dacc_scan::anchors::emit_markup(&self.registry(), &[self.src().as_path()], &self.out())
    }
}

/// Маркер на действующем решении принят и записан: место и решение попадают
/// в таблицу `GOVERNED`, в том числе для метода внутри `impl`.
#[test]
fn a_marker_on_an_active_decision_is_recorded() {
    let fixture = Fixture::new(
        "active",
        "pub fn other() {}\n\n#[dacc_derive::governed_by(\"adr-2026-001\")]\npub fn step() {}\n\n\
         pub struct S;\nimpl S {\n    #[dacc_derive::governed_by(\"adr-2026-003\")]\n    pub fn m() {}\n}\n",
    );
    fixture
        .emit()
        .expect("маркер на действующем решении отвергнут");

    let found =
        dacc_scan::anchors::scan_governed(&[fixture.src().as_path()]).expect("скан маркеров");
    let places: Vec<(&str, u32)> = found.iter().map(|g| (g.adr.as_str(), g.line)).collect();
    assert_eq!(
        places,
        [("adr-2026-001", 3), ("adr-2026-003", 8)],
        "{found:?}"
    );

    let table = fs::read_to_string(fixture.out().join("governed.rs")).expect("governed.rs");
    assert!(
        table.contains("pub const GOVERNED: &[(&str, AdrRef)]"),
        "{table}"
    );
    assert!(
        table.contains("lib.rs:3\", crate::adr::adr_2026_001"),
        "{table}"
    );
    assert!(
        table.contains("lib.rs:8\", crate::adr::adr_2026_003"),
        "{table}"
    );
}

/// Антивакуум: без маркеров скан успешен и таблица пуста, но существует —
/// отсутствие файла не выдаётся за «ничего не нашли».
#[test]
fn no_markers_give_an_empty_table() {
    let fixture = Fixture::new("none", "pub fn plain() {}\n");
    fixture.emit().expect("дерево без маркеров отвергнуто");
    let table = fs::read_to_string(fixture.out().join("governed.rs")).expect("governed.rs");
    assert!(
        table.contains("pub const GOVERNED: &[(&str, AdrRef)] = &[\n    ];"),
        "{table}"
    );
}

/// Решения нет в реестре: ошибка называет файл, строку и решение.
#[test]
fn a_marker_on_a_missing_decision_is_refused() {
    let fixture = Fixture::new(
        "missing",
        "pub fn a() {}\n\n#[dacc_derive::governed_by(\"adr-2026-999\")]\npub fn b() {}\n",
    );
    let text = fixture
        .emit()
        .expect_err("несуществующее решение принято")
        .to_string();
    let file = fixture.src().join("lib.rs").display().to_string();
    assert!(
        text.contains(&format!("{file}:3:")),
        "нет файла и строки: {text}"
    );
    assert!(
        text.contains("adr-2026-999") && text.contains("does not exist"),
        "нет названия решения и причины: {text}"
    );
}

/// Решение заменено: ошибка говорит «superseded» и называет замену.
#[test]
fn a_marker_on_a_superseded_decision_names_its_replacement() {
    let fixture = Fixture::new(
        "superseded",
        "#[dacc_derive::governed_by(\"adr-2026-002\")]\npub fn b() {}\n",
    );
    let text = fixture
        .emit()
        .expect_err("заменённое решение принято")
        .to_string();
    let file = fixture.src().join("lib.rs").display().to_string();
    assert!(
        text.contains(&format!("{file}:1:")),
        "нет файла и строки: {text}"
    );
    assert!(
        text.contains("superseded by adr-2026-003"),
        "нет замены решения: {text}"
    );
}

/// Негодный аргумент отвергается и в скане (маркер мог не попасть в сборку).
#[test]
fn a_malformed_marker_is_refused_with_its_line() {
    let fixture = Fixture::new(
        "malformed",
        "\n#[dacc_derive::governed_by(42)]\npub fn b() {}\n",
    );
    let text = fixture
        .emit()
        .expect_err("негодный аргумент принят")
        .to_string();
    let file = fixture.src().join("lib.rs").display().to_string();
    assert!(
        text.contains(&format!("{file}:2:")),
        "нет файла и строки: {text}"
    );
    assert!(text.contains("governed_by"), "{text}");
}
