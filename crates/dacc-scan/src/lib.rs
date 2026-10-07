//! The decision-registry scan and the generation of the constants module.
//!
//! The key mechanism: a reference between documents is a path to a constant, not
//! a number. The constants are generated here, from the registry text, so removing
//! a document makes a reference to it fail to resolve — an ordinary compiler error.
//!
//! It works on file TEXT, not on the compiled crate, so there is no cycle of "the
//! registry generates the constants it itself uses". The cost of parsing text is a
//! second source of truth: the scan classifies a record by tokens, and the compiler
//! computes its value. The generated code therefore checks one against the other
//! with constant assertions, and a mismatch becomes a compile error instead of a
//! silently wrong constants module.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]

pub mod anchors;
pub mod baseline;
pub mod journal;
pub mod plan;
pub use anchors::{emit_anchor_refs, emit_anchors, scan_anchors, AnchorMode, ScannedAnchor};

use std::{collections::HashSet, fmt::Write as _, fs, path::Path};

use dacc_core::anchor_rules::slug_ident;

/// Запись скана слоя знания: идентификатор — slug из имени файла.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScannedSlug {
    /// Идентификатор документа — имя файла без расширения (`adr-2026-001`).
    pub slug: String,
    pub status: Status,
    /// Абсолютный путь к файлу.
    pub file: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Draft,
    Active,
    Deprecated,
    SupersededBy,
}

/// Конструкторы, допустимые только в порождённом коде. Их появление в тексте
/// реестра — обход невыразимости, а не опечатка.
#[dacc_derive::doc_anchor(id = "bypass-idents")]
const BYPASS_IDENTS: [&str; 2] = ["__from_scan", "__new_unchecked"];

#[derive(Debug)]
pub enum ScanError {
    Io(String),
    Parse {
        file: String,
        detail: String,
    },
    /// Имя файла не каноническое для идентификатора внутри него.
    IdMismatch {
        file: String,
        declared: u32,
        expected: String,
    },
    /// В тексте реестра вызван конструктор, предназначенный скану.
    Bypass {
        file: String,
        ident: String,
    },
    /// Разметка кода записана с ошибкой.
    Anchor {
        file: String,
        line: usize,
        detail: String,
    },
    /// Инлайн-ссылка прозы указывает на несуществующую разметку (решение 24).
    InlineLink {
        file: String,
        detail: String,
    },
    /// Скан-паттерн протух: положительный контроль перестал матчиться, и ноль
    /// сырых совпадений выглядел бы как чистое дерево, а не как умершая
    /// проверка (anti-vacuity).
    DeadPattern {
        ident: String,
    },
}

impl ScanError {
    /// Способ исправления — обязательная подсказка «как чинить». У каждого
    /// варианта она есть по построению, поэтому нарушение без способа
    /// исправления невыразимо.
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::Io(_) => "check the path and permissions of the file",
            Self::Parse { .. } => "correct the syntax of the file",
            Self::IdMismatch { .. } => "rename the file to match the identifier",
            Self::Bypass { .. } => "reference the constant instead of calling the constructor",
            Self::Anchor { .. } => "correct the anchor id, mode or key",
            Self::InlineLink { .. } => "mark the referenced symbol with #[doc_anchor]",
            Self::DeadPattern { .. } => {
                "restore the generated constructor or update the scan pattern"
            }
        }
    }
}

impl std::fmt::Display for ScanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(m) => write!(f, "i/o: {m} — fix: {}", self.fix()),
            Self::Parse { file, detail } => write!(f, "{file}: not parsed: {detail} — fix: {}", self.fix()),
            Self::IdMismatch { file, declared, expected } => write!(
                f,
                "{file}: identifier {declared} requires the file name {expected}.rs — fix: {}",
                self.fix()
            ),
            Self::Bypass { file, ident } => write!(
                f,
                "{file}: `{ident}` is allowed in generated code only; a reference in the registry is a path to a constant — fix: {}",
                self.fix()
            ),
            Self::Anchor { file, line, detail } => {
                write!(f, "{file}:{line}: code anchor: {detail} — fix: {}", self.fix())
            }
            Self::InlineLink { file, detail } => {
                write!(f, "{file}: inline link: {detail} — fix: {}", self.fix())
            }
            Self::DeadPattern { ident } => write!(
                f,
                "anti-vacuity: the scan pattern for `{ident}` is dead — its positive control no longer matches — fix: {}",
                self.fix()
            ),
        }
    }
}

/// Сканирует каталог реестра спецификаций (`rfc!`).
pub fn scan_specs(dir: &Path) -> Result<Vec<ScannedSlug>, ScanError> {
    scan_slug_dir(dir, "rfc")
}

/// Сканирует каталог реестра решений (`adr!`).
pub fn scan_decisions(dir: &Path) -> Result<Vec<ScannedSlug>, ScanError> {
    scan_slug_dir(dir, "adr")
}

/// Извлекает из прозы ссылки формы `` `[id]` `` (решение 24): обратные кавычки,
/// квадратные скобки с slug-идентификатором разметки, закрывающие обратные
/// кавычки. Только эта форма проверяется; свободное упоминание имени символа
/// ссылкой не является и не извлекается.
pub fn extract_inline_links(text: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let Some(pos) = text[i..].find('`') else {
            break;
        };
        let at = i + pos;
        let after = &text[at + 1..];
        if let Some(rest) = after.strip_prefix('[') {
            if let Some(end) = rest.find(']') {
                let id = &rest[..end];
                if rest[end + 1..].starts_with('`')
                    && dacc_core::anchor_rules::check_slug_id(id).is_ok()
                {
                    links.push(id.to_owned());
                }
            }
        }
        i = at + 1;
    }
    links
}

/// Сверяет инлайн-ссылки прозы файла реестра с разметкой: несуществующий
/// якорь — отказ (решение 24).
pub fn check_inline_links(
    text: &str,
    file: &str,
    anchors: &HashSet<&str>,
) -> Result<(), ScanError> {
    for id in extract_inline_links(text) {
        if !anchors.contains(id.as_str()) {
            return Err(ScanError::InlineLink {
                file: file.to_owned(),
                detail: format!(
                    "prose link `[{id}]` references an anchor that is not marked with `#[doc_anchor]`"
                ),
            });
        }
    }
    Ok(())
}

/// Сверяет инлайн-ссылки всех файлов каталога реестра (`adr` или `rfc`).
fn check_inline_links_in_dir(dir: &Path, anchors: &HashSet<&str>) -> Result<(), ScanError> {
    let entries =
        fs::read_dir(dir).map_err(|e| ScanError::Io(format!("{}: {e}", dir.display())))?;
    for entry in entries {
        let path = entry.map_err(|e| ScanError::Io(e.to_string()))?.path();
        let is_rs = path.extension().is_some_and(|e| e == "rs");
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if !is_rs || stem == "mod" {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| ScanError::Io(e.to_string()))?;
        check_inline_links(&text, &path.display().to_string(), anchors)?;
    }
    Ok(())
}

/// имя его файла (slug), а не число внутри макроса.
fn scan_slug_dir(dir: &Path, macro_name: &str) -> Result<Vec<ScannedSlug>, ScanError> {
    let mut found = Vec::new();
    let entries =
        fs::read_dir(dir).map_err(|e| ScanError::Io(format!("{}: {e}", dir.display())))?;

    for entry in entries {
        let path = entry.map_err(|e| ScanError::Io(e.to_string()))?.path();
        let is_rs = path.extension().is_some_and(|e| e == "rs");
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_owned();
        if !is_rs || stem == "mod" {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| ScanError::Io(e.to_string()))?;
        let mut decision = parse_slug_entry(&text, &stem, macro_name)?;
        decision.file = path.display().to_string();
        found.push(decision);
    }
    found.sort_by(|a, b| a.slug.cmp(&b.slug));
    Ok(found)
}

/// Разбирает один файл реестра слоя знания: находит вызов макроса
/// регистрации, извлекает статус, а идентификатор принимает из имени файла.
pub fn parse_slug_entry(
    text: &str,
    module: &str,
    macro_name: &str,
) -> Result<ScannedSlug, ScanError> {
    let file = syn::parse_file(text).map_err(|e| ScanError::Parse {
        file: module.into(),
        detail: e.to_string(),
    })?;

    let mac = file
        .items
        .iter()
        .find_map(|item| match item {
            // Путь может быть как `adr!`, так и `dacc_knowledge::adr!` —
            // значим только последний сегмент.
            syn::Item::Macro(m)
                if m.mac
                    .path
                    .segments
                    .last()
                    .is_some_and(|s| s.ident == macro_name) =>
            {
                Some(&m.mac)
            }
            _ => None,
        })
        .ok_or_else(|| ScanError::Parse {
            file: module.into(),
            detail: format!("no {macro_name}! call found"),
        })?;

    // Идентификатор — само имя файла, и оно обязано быть допустимым slug.
    // Инъективность отображения «slug → имя константы» гарантирует, что два
    // документа не дадут одну константу (атака E2 в слое знания).
    dacc_core::anchor_rules::check_slug_id(module).map_err(|detail| ScanError::Parse {
        file: module.into(),
        detail,
    })?;

    if let Some(ident) = find_bypass(text) {
        return Err(ScanError::Bypass {
            file: module.into(),
            ident,
        });
    }

    let tokens: Vec<_> = mac.tokens.clone().into_iter().collect();
    let status = extract_status(&tokens);
    Ok(ScannedSlug {
        slug: module.to_owned(),
        status,
        file: String::new(),
    })
}

/// Разбирает один файл реестра решений: идентификатор — имя файла (slug).
pub fn parse_decision(text: &str, module: &str) -> Result<ScannedSlug, ScanError> {
    parse_slug_entry(text, module, "adr")
}

/// Ищет конструкторы скана во всём тексте файла, включая вложенные группы.
/// Проза в строковых литералах и комментарии токенами-идентификаторами не
/// являются, поэтому упоминание в тексте решения ложной тревоги не даёт.
fn find_bypass(text: &str) -> Option<String> {
    let stream: proc_macro2::TokenStream = text.parse().ok()?;
    find_bypass_in(stream)
}

fn find_bypass_in(stream: proc_macro2::TokenStream) -> Option<String> {
    stream.into_iter().find_map(|t| match t {
        proc_macro2::TokenTree::Ident(i) => {
            let name = i.to_string();
            BYPASS_IDENTS.contains(&name.as_str()).then_some(name)
        }
        proc_macro2::TokenTree::Group(g) => find_bypass_in(g.stream()),
        _ => None,
    })
}

/// Anti-vacuity: скан-паттерн, у которого ноль сырых совпадений, неотличим от
/// чистого дерева. Положительный контроль держит паттерн живым: конструктор,
/// который скан ищет как обход, обязан по-прежнему порождаться самим сканом.
/// Если порождённый код перестал нести это имя, поиск протух — ошибка сборки,
/// а не тихо чистое дерево.
fn check_bypass_patterns_live(generated: &str) -> Result<(), ScanError> {
    // Скан сам порождает `__from_scan` в каждом модуле ссылок; `__new_unchecked`
    // порождается макросами объявления dacc-core и жив, пока те компилируются.
    // Скан держит положительный контроль за тем именем, которое сам наблюдает.
    if !generated.contains("__from_scan") {
        return Err(ScanError::DeadPattern {
            ident: "__from_scan".to_owned(),
        });
    }
    Ok(())
}

/// Классификация по токенам верхнего уровня. Может ошибиться на необычной
/// записи статуса — поэтому порождённый код сверяет её с вычисленным
/// значением (`emit_refs`).
fn extract_status(tokens: &[proc_macro2::TokenTree]) -> Status {
    let idents: Vec<String> = tokens
        .iter()
        .filter_map(|t| match t {
            proc_macro2::TokenTree::Ident(i) => Some(i.to_string()),
            _ => None,
        })
        .collect();

    let after_status = idents
        .iter()
        .position(|i| i == "status")
        .and_then(|p| idents.get(p + 1..));

    match after_status.and_then(|rest| {
        rest.iter().find(|i| {
            matches!(
                i.as_str(),
                "Draft" | "Active" | "Deprecated" | "SupersededBy"
            )
        })
    }) {
        Some(s) if s == "Active" => Status::Active,
        Some(s) if s == "Deprecated" => Status::Deprecated,
        Some(s) if s == "SupersededBy" => Status::SupersededBy,
        _ => Status::Draft,
    }
}

/// Порождает модуль констант и агрегированный список.
///
/// Константы разложены по подмодулям так, чтобы ссылка не того класса была
/// невыразима: `Retirement` принимает только `superseded::*`.
#[dacc_derive::doc_anchor(id = "reference-constants")]
pub fn emit_refs(decisions: &[ScannedSlug]) -> String {
    let mut out = String::from("// GENERATED by dacc-scan. Do not edit.\n\n");

    // Каждый публичный элемент документирован: порождённый код собирается под
    // строгим профилем lints продукта (решение 16).
    for d in decisions {
        let ident = slug_ident(&d.slug);
        let slug = d.slug.as_str();
        let file = d.file.as_str();
        let _ = writeln!(
            out,
            "/// Decision {slug}.\n#[path = {file:?}]\npub mod {ident};"
        );
    }

    out.push_str("\n/// References to decisions: a path to a constant instead of a number.\n#[allow(non_upper_case_globals, unused_imports)]\npub mod adr {\n    use dacc_core::AdrRef;\n");
    for d in decisions {
        let ident = slug_ident(&d.slug);
        let slug = d.slug.as_str();
        let _ = writeln!(
            out,
            "    /// Reference to decision {slug}.\n    pub const {ident}: AdrRef = AdrRef::__from_scan({slug:?});"
        );
    }
    out.push_str("}\n\n");

    out.push_str("/// Superseded decisions only: retiring live code is inexpressible.\n");
    out.push_str("#[allow(non_upper_case_globals, unused_imports)]\npub mod superseded {\n    use dacc_core::SupersededRef;\n");
    for d in decisions
        .iter()
        .filter(|d| d.status == Status::SupersededBy)
    {
        let ident = slug_ident(&d.slug);
        let slug = d.slug.as_str();
        let _ = writeln!(
            out,
            "    /// Reference to superseded decision {slug}.\n    pub const {ident}: SupersededRef = SupersededRef::__from_scan({slug:?});"
        );
    }
    out.push_str("}\n\n");

    out.push_str(
        "// Scan cross-checked against the compiler: the scan classifies by tokens, the\n",
    );
    out.push_str(
        "// compiler evaluates the value. A divergence is a constant evaluation error (E0080).\n",
    );
    for d in decisions {
        let ident = slug_ident(&d.slug);
        let slug = d.slug.as_str();
        let (neg, what) = if d.status == Status::SupersededBy {
            ("", "superseded")
        } else {
            ("!", "not superseded")
        };
        let _ = writeln!(
            out,
            "const _: () = assert!({neg}matches!({ident}::DECISION.status, ::dacc_knowledge::DocStatus::SupersededBy(_)), \"dacc-scan: by its text {slug} is {what}, the compiler evaluated otherwise\");"
        );
    }

    out.push_str(
        "\n/// All decisions of the registry: the slug id and the document.\npub static ALL: &[(&str, &dacc_knowledge::ArchitectureDecision)] = &[\n",
    );
    for d in decisions {
        let ident = slug_ident(&d.slug);
        let slug = d.slug.as_str();
        let _ = writeln!(out, "    ({slug:?}, &{ident}::DECISION),");
    }
    out.push_str("];\n");

    out.push_str(
        "\n/// Decisions and their norm marker: the slug and `introduces_norm`.\npub static NORM_ADRS: &[(&str, bool)] = &[\n",
    );
    for d in decisions {
        let ident = slug_ident(&d.slug);
        let slug = d.slug.as_str();
        let _ = writeln!(out, "    ({slug:?}, {ident}::DECISION.introduces_norm),");
    }
    out.push_str("];\n");
    out
}

/// Порождает модуль констант для реестра спецификаций.
pub fn emit_spec_refs(specs: &[ScannedSlug]) -> String {
    let mut out = String::from("// GENERATED by dacc-scan. Do not edit.\n\n");
    for s in specs {
        let ident = slug_ident(&s.slug);
        let slug = s.slug.as_str();
        let file = s.file.as_str();
        let _ = writeln!(
            out,
            "/// Specification {slug}.\n#[path = {file:?}]\npub mod {ident};"
        );
    }
    out.push_str("\n/// References to specifications: a path to a constant instead of a number.\n#[allow(non_upper_case_globals, unused_imports)]\npub mod rfc {\n    use dacc_core::RfcRef;\n");
    for s in specs {
        let ident = slug_ident(&s.slug);
        let slug = s.slug.as_str();
        let _ = writeln!(
            out,
            "    /// Reference to specification {slug}.\n    pub const {ident}: RfcRef = RfcRef::__from_scan({slug:?});"
        );
    }
    out.push_str("}\n\n");
    out.push_str(
        "\n/// All specifications of the registry: the slug id and the document.\npub static ALL_SPECS: &[(&str, &dacc_knowledge::DomainSpecification)] = &[\n",
    );
    for s in specs {
        let ident = slug_ident(&s.slug);
        let slug = s.slug.as_str();
        let _ = writeln!(out, "    ({slug:?}, &{ident}::SPEC),");
    }
    out.push_str("];\n");

    out.push_str(
        "\n/// Specifications and their norm marker: the slug and `introduces_norm`.\npub static NORM_RFCS: &[(&str, bool)] = &[\n",
    );
    for s in specs {
        let ident = slug_ident(&s.slug);
        let slug = s.slug.as_str();
        let _ = writeln!(out, "    ({slug:?}, {ident}::SPEC.introduces_norm),");
    }
    out.push_str("];\n");
    out
}

/// Порядковый номер из slug вида `adr-2026-047`: серия `adr-2026`, номер 47.
/// Slug без числового хвоста после года номера не имеет и серии не начинает.
fn ordinal_of(slug: &str) -> Option<(String, u16)> {
    let (series, ordinal) = slug.rsplit_once('-')?;
    if ordinal.is_empty() || !ordinal.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let year = series.rsplit_once('-').map_or(series, |(_, tail)| tail);
    if year.len() != 4 || !year.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    ordinal
        .parse()
        .ok()
        .map(|number| (series.to_owned(), number))
}

/// Имя класса статуса — вариант порождённого перечисления и текст отказа.
fn class_name(status: Status) -> &'static str {
    match status {
        Status::Draft => "Draft",
        Status::Active => "Active",
        Status::Deprecated => "Deprecated",
        Status::SupersededBy => "SupersededBy",
    }
}

/// Счётчики одного вида документов в модуле `counts`.
fn emit_counts(out: &mut String, label: &str, singular: &str, entries: &[ScannedSlug]) {
    let count = |class: Status| entries.iter().filter(|e| e.status == class).count();
    let _ = writeln!(
        out,
        "    /// {singular} in the registry.\n    pub const {label}: usize = {};",
        entries.len()
    );
    for (class, suffix) in [
        (Status::Draft, "DRAFT"),
        (Status::Active, "ACTIVE"),
        (Status::Deprecated, "DEPRECATED"),
        (Status::SupersededBy, "SUPERSEDED"),
    ] {
        let name = class_name(class).to_ascii_lowercase();
        let _ = writeln!(
            out,
            "    /// {singular} classified as {name} by the scan.\n    pub const {label}_{suffix}: usize = {};",
            count(class)
        );
    }
}

/// Порождает модуль выводимых значений (работа w-derived-prose): порядковые
/// номера, статусы и счётчики считает скан, а не человек — git log и grep для
/// них больше не нужны. Граница выводимого и смысловой прозы названа в самих
/// константах: проза остаётся предметом ревью и сюда не попадает.
#[dacc_derive::doc_anchor(id = "derived-classification")]
pub fn emit_derived(decisions: &[ScannedSlug], specs: &[ScannedSlug]) -> String {
    let mut out = String::from("// GENERATED by dacc-scan. Do not edit.\n");
    out.push_str("//\n");
    out.push_str("// Derived and prose: the boundary is named here (work w-derived-prose).\n");
    out.push_str("// The scan computes every value below; a person neither writes nor recounts\n");
    out.push_str("// them. The semantic prose of the records -- context, decision, trade-offs,\n");
    out.push_str("// constraints, goals, invariants -- stays under human review and is never\n");
    out.push_str("// derived from the text.\n\n");

    out.push_str(
        "/// The boundary of the derived: these values the scan computes.\npub const DERIVED_BY_SCAN: &[&str] = &[\"ordinals\", \"statuses\", \"counts\"];\n\n",
    );
    out.push_str("/// The boundary of the review: this prose people write and read.\n");
    out.push_str("pub const PROSE_UNDER_REVIEW: &[&str] = &[\n");
    for field in [
        "title",
        "context",
        "decision",
        "trade_offs",
        "constraints",
        "goal",
        "input_contract",
        "output_contract",
        "invariants",
        "statement",
        "rationale",
        "angle",
        "findings",
    ] {
        let _ = writeln!(out, "    {field:?},");
    }
    out.push_str("];\n\n");

    // Номера: серии собираются из slug, порядок внутри серии — по числу.
    let mut numbered: Vec<(String, u16, &str)> = Vec::new();
    for entry in decisions.iter().chain(specs.iter()) {
        if let Some((series, number)) = ordinal_of(&entry.slug) {
            numbered.push((series, number, entry.slug.as_str()));
        }
    }
    numbered.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));

    out.push_str("/// Ordinal numbers of documents: the scan derives them from the slugs.\n");
    out.push_str("#[allow(non_upper_case_globals)]\npub mod ordinals {\n");
    for (_, number, slug) in &numbered {
        let ident = slug_ident(slug);
        let _ = writeln!(
            out,
            "    /// The ordinal of {slug} within its series.\n    pub const {ident}: u16 = {number};"
        );
    }
    let mut series_seen: Vec<String> = Vec::new();
    for (series, _, _) in &numbered {
        if series_seen.last().map(String::as_str) != Some(series.as_str()) {
            series_seen.push(series.clone());
        }
    }
    for series in &series_seen {
        let last = numbered
            .iter()
            .filter(|(s, _, _)| s == series)
            .map(|(_, n, _)| *n)
            .next_back()
            .unwrap_or(0);
        let upper = series.replace('-', "_").to_ascii_uppercase();
        let _ = writeln!(
            out,
            "    /// The next free ordinal of the {series} series.\n    pub const NEXT_{upper}: u16 = {};",
            last + 1
        );
    }
    for series in &series_seen {
        let numbers: Vec<u16> = numbered
            .iter()
            .filter(|(s, _, _)| s == series)
            .map(|(_, n, _)| *n)
            .collect();
        let upper = series.replace('-', "_").to_ascii_uppercase();
        let listed = numbers
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            out,
            "    /// Ordinal numbers of the {series} series, in order.\n    const SERIES_{upper}: &[u16] = &[{listed}];\n"
        );
    }
    if !series_seen.is_empty() {
        out.push_str("    /// Whether every next number follows the previous one.\n");
        out.push_str("    const fn contiguous(numbers: &[u16]) -> bool {\n");
        out.push_str("        let mut i = 1;\n        while i < numbers.len() {\n");
        out.push_str(
            "            if numbers[i - 1] + 1 != numbers[i] {\n                return false;\n            }\n            i += 1;\n        }\n        true\n    }\n\n",
        );
        out.push_str(
            "    // Contiguity is evaluated by the compiler: a gap or a duplicate among\n",
        );
        out.push_str("    // the numbers is a constant evaluation error (E0080).\n");
        for series in &series_seen {
            let upper = series.replace('-', "_").to_ascii_uppercase();
            let _ = writeln!(
                out,
                "    const _: () = assert!(contiguous(SERIES_{upper}), \"dacc-scan: the {series} series of ordinal numbers is not contiguous\");\n"
            );
        }
    }
    out.push_str("}\n\n");

    out.push_str(
        "/// Status classes of documents: the scan classifies every record by its text.\n",
    );
    out.push_str("#[allow(non_upper_case_globals)]\npub mod statuses {\n");
    out.push_str(
        "    /// The status class of a document.\n    #[derive(Debug, Clone, Copy, PartialEq, Eq)]\n    pub enum Status {\n",
    );
    out.push_str("        /// The record is a draft.\n        Draft,\n");
    out.push_str("        /// The record is active.\n        Active,\n");
    out.push_str("        /// The record is deprecated.\n        Deprecated,\n");
    out.push_str(
        "        /// The record is superseded by another one.\n        SupersededBy,\n    }\n\n",
    );
    out.push_str("    impl Status {\n");
    out.push_str(
        "        /// The numeric class code, compared in the constants below.\n        #[must_use]\n        pub const fn code(self) -> u8 {\n            match self {\n",
    );
    out.push_str(
        "                Self::Draft => 0,\n                Self::Active => 1,\n                Self::Deprecated => 2,\n                Self::SupersededBy => 3,\n            }\n        }\n\n",
    );
    out.push_str(
        "        /// The class of the status the compiler evaluated.\n        #[must_use]\n        pub const fn of(status: &::dacc_knowledge::DocStatus) -> Self {\n            match status {\n",
    );
    out.push_str(
        "                ::dacc_knowledge::DocStatus::Draft => Self::Draft,\n                ::dacc_knowledge::DocStatus::Active => Self::Active,\n",
    );
    out.push_str(
        "                ::dacc_knowledge::DocStatus::Deprecated => Self::Deprecated,\n                ::dacc_knowledge::DocStatus::SupersededBy(_) => Self::SupersededBy,\n            }\n        }\n    }\n\n",
    );
    for entry in decisions.iter().chain(specs.iter()) {
        let ident = slug_ident(&entry.slug);
        let slug = entry.slug.as_str();
        let class = class_name(entry.status);
        let _ = writeln!(
            out,
            "    /// The status of {slug}, classified by the scan.\n    pub const {ident}: Status = Status::{class};"
        );
    }
    out.push_str("}\n\n");

    out.push_str("// Scan cross-checked against the compiler for every class: the scan reads\n");
    out.push_str("// the text, the compiler evaluates the value. A divergence is a constant\n");
    out.push_str("// evaluation error (E0080).\n");
    for (entry, value) in decisions
        .iter()
        .map(|e| (e, "DECISION"))
        .chain(specs.iter().map(|e| (e, "SPEC")))
    {
        let ident = slug_ident(&entry.slug);
        let slug = entry.slug.as_str();
        let class = class_name(entry.status);
        let _ = writeln!(
            out,
            "const _: () = assert!(statuses::{ident}.code() == statuses::Status::of(&{ident}::{value}.status).code(), \"dacc-scan: by its text {slug} is {class}, the compiler evaluated otherwise\");"
        );
    }
    out.push('\n');

    out.push_str("/// Counters derived by the scan: counted over the registry, not by hand.\n");
    out.push_str("pub mod counts {\n");
    emit_counts(&mut out, "DECISIONS", "Decisions", decisions);
    emit_counts(&mut out, "SPECS", "Specifications", specs);
    out.push_str("}\n");
    out
}

/// Библиотечная точка входа раскладки реестра (решение 27): скан решений,
/// спецификаций, плана и журнала, порождение и запись всех файлов в `out_dir`.
/// build.rs потребителя сводится к одному вызову; каталоги реестра ожидаются в
/// корне `registry_dir` — он же корень крейта документов.
pub fn emit_registry(
    registry_dir: &Path,
    src_dirs: &[&Path],
    out_dir: &Path,
) -> Result<(), ScanError> {
    // Разметка кода нужна раньше остального: по ней сверяются инлайн-ссылки
    // прозы решений и спецификаций (решение 24).
    let anchors = anchors::scan_anchors(src_dirs)?;
    let anchor_ids: HashSet<&str> = anchors.iter().map(|a| a.id.as_str()).collect();
    check_inline_links_in_dir(&registry_dir.join("adr"), &anchor_ids)?;
    check_inline_links_in_dir(&registry_dir.join("rfc"), &anchor_ids)?;

    let decisions = scan_decisions(&registry_dir.join("adr"))?;
    let adr_refs = emit_refs(&decisions);
    check_bypass_patterns_live(&adr_refs)?;
    write_file(out_dir, "adr.rs", &adr_refs)?;

    let specs = scan_specs(&registry_dir.join("rfc"))?;
    write_file(out_dir, "rfc.rs", &emit_spec_refs(&specs))?;

    // Выводимое: номера, статусы и счётчики порождаются, а не пишутся руками
    // (работа w-derived-prose).
    write_file(out_dir, "derived.rs", &emit_derived(&decisions, &specs))?;

    let thrusts = plan::scan_plan(&registry_dir.join("thrust"), &plan::THRUSTS)?;
    let slices = plan::scan_plan(&registry_dir.join("slice"), &plan::SLICES)?;
    let work = plan::scan_plan(&registry_dir.join("work"), &plan::WORK)?;
    let obligations = plan::scan_plan(&registry_dir.join("obligation"), &plan::OBLIGATIONS)?;
    let limitations = plan::scan_plan(&registry_dir.join("limitation"), &plan::LIMITATIONS)?;
    let upgrades = plan::scan_plan(&registry_dir.join("upgrade"), &plan::UPGRADES)?;
    let invariants = plan::scan_plan(&registry_dir.join("invariant"), &plan::INVARIANTS)?;
    let reviews = plan::scan_plan(&registry_dir.join("review"), &plan::REVIEWS)?;
    let guarantees = plan::scan_plan(&registry_dir.join("guarantee"), &plan::GUARANTEES)?;
    let levels = plan::scan_plan(&registry_dir.join("level"), &plan::LEVELS)?;
    let admissions = plan::scan_plan(&registry_dir.join("admission"), &plan::ADMISSIONS)?;
    let mut code = plan::emit_plan(&thrusts, &plan::THRUSTS);
    code.push_str(&plan::emit_plan(&slices, &plan::SLICES));
    code.push_str(&plan::emit_plan(&work, &plan::WORK));
    code.push_str(&plan::emit_plan(&obligations, &plan::OBLIGATIONS));
    code.push_str(&plan::emit_plan(&limitations, &plan::LIMITATIONS));
    code.push_str(&plan::emit_plan(&upgrades, &plan::UPGRADES));
    code.push_str(&plan::emit_plan(&invariants, &plan::INVARIANTS));
    code.push_str(&plan::emit_plan(&reviews, &plan::REVIEWS));
    code.push_str(&plan::emit_plan(&guarantees, &plan::GUARANTEES));
    code.push_str(&plan::emit_plan(&levels, &plan::LEVELS));
    code.push_str(&plan::emit_plan(&admissions, &plan::ADMISSIONS));
    code.push_str(&plan::emit_work_checks(&work));
    code.push_str(&plan::emit_toil_checks(&work));
    code.push_str(&plan::emit_obligation_checks(&obligations));
    code.push_str(&plan::emit_limitation_checks(&limitations));
    code.push_str(&plan::emit_norm_checks(
        !work.is_empty() || !obligations.is_empty(),
    ));
    write_file(out_dir, "plan.rs", &code)?;

    let journal = journal::scan_journal(
        &registry_dir.join("journal.toml"),
        &registry_dir.join("journal"),
        &work,
    )?;
    write_file(out_dir, "journal.rs", &journal)?;

    write_file(out_dir, "commit.rs", &commit_constant())?;

    for dir in [
        "adr",
        "rfc",
        "thrust",
        "slice",
        "work",
        "obligation",
        "limitation",
        "upgrade",
        "invariant",
        "review",
        "guarantee",
        "level",
        "admission",
        "journal",
        "journal.toml",
    ] {
        println!("cargo::rerun-if-changed={dir}");
    }
    Ok(())
}

#[cfg(test)]
mod tests;

fn write_file(out_dir: &Path, name: &str, text: &str) -> Result<(), ScanError> {
    fs::write(out_dir.join(name), text).map_err(|error| ScanError::Io(format!("{name}: {error}")))
}

/// Коммит, из которого собран реестр; вне репозитория git — неизвестен.
fn commit_constant() -> String {
    let commit = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .unwrap_or_default();
    format!(
        "/// The git commit this registry was built from.\npub static COMMIT: &str = {commit:?};\n"
    )
}
