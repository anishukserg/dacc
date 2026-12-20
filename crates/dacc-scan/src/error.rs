//! Ошибка скана: структурированное нарушение с подсказкой «как чинить».

/// Место в тексте файла: строка с единицы, столбец с единицы (в символах).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

/// Ошибка скана реестра. Реализует [`std::error::Error`], поэтому `?`
/// переносит её в `Box<dyn Error>` в `build.rs` потребителя. Перечисление
/// неполное: новый вид нарушения не ломает сопоставление у потребителя.
#[derive(Debug)]
#[non_exhaustive]
pub enum ScanError {
    Io(String),
    /// Файл не разобран. `file` — путь файла, как его видел скан (у разбора
    /// одной строки текста — имя модуля), `position` — начало ошибки, если
    /// разборщик его назвал.
    Parse {
        file: String,
        position: Option<Position>,
        detail: String,
    },
    /// Имя файла не каноническое для идентификатора внутри него.
    IdMismatch {
        file: String,
        declared: String,
        expected: String,
    },
    /// В тексте реестра вызван конструктор, предназначенный скану.
    Bypass {
        file: String,
        ident: String,
    },
    /// Файл реестра подключает код мимо скана (`include!`, `#[path]`, ...).
    Import {
        file: String,
        construct: String,
    },
    /// Разметка кода записана с ошибкой.
    Anchor {
        file: String,
        line: usize,
        detail: String,
    },
    /// Маркер `governed_by` записан с ошибкой или называет решение, которым код
    /// управляться не может (нет в реестре, замещено, не действует).
    Governed {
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
    /// Член рабочего пространства покрыт не ровно одной записью component!.
    Coverage {
        file: String,
        detail: String,
    },
    /// Сторонняя прямая зависимость снимка покрыта не ровно одной записью `third_party!`, либо запись
    /// называет пакет, от которого не зависит ни один член.
    ThirdParty {
        file: String,
        detail: String,
    },
    /// Снимок рабочего пространства прежнего формата: скан его не читает, потому что граф судится
    /// по виду зависимости, а подставить вид нечем. Снимок порождён, и лечит его команда.
    StaleSnapshot {
        file: String,
        detail: String,
    },
}

/// Подсказка к ошибке разбора файла, где есть `\|`: ловушку создаёт язык шаблона, не Rust.
const PIPE_HINT: &str = "`\\|` is not an escape in an ordinary Rust string: write the pattern as a raw string, r\"a \\| b\", or double the backslash, \"a \\\\| b\"";

/// Подсказка к ошибке разбора файла, где в `pattern:` обычная строка с кавычкой внутри: кавычка атома
/// (решение 70) кончает строку Rust, и остаток шаблона читается как код.
const QUOTE_HINT: &str = "a quote inside a pattern ends an ordinary Rust string: write the pattern as a raw string, r#\"( \"A_\"* \"#, or put a backslash before every inner quote, \"( \\\"A_\\\"* \"";

/// В тексте есть `pattern:` с обычной строкой, за чьей закрывающей кавычкой идёт не конец параметра
/// (`,`, `)`, `}`, комментарий или конец текста), а продолжение: в `pattern: "( "A_"* "` строка
/// кончается на второй кавычке, и дальше идёт `A_`. Проверка грубая: файл, не разобравшийся по другой
/// причине (пропущена запятая после шаблона), может получить подсказку зря, как у `\|`; сырая строка
/// и верно экранированная кавычка её не вызывают.
fn pattern_with_inner_quote(text: &str) -> bool {
    text.match_indices("pattern:").any(|(at, key)| {
        let Some(rest) = text
            .get(at + key.len()..)
            .and_then(|tail| tail.trim_start().strip_prefix('"'))
        else {
            return false;
        };
        let mut chars = rest.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => {
                    chars.next();
                }
                '"' => {
                    let next = chars.as_str().trim_start().chars().next();
                    return !matches!(next, None | Some(',' | ')' | '}' | '/'));
                }
                _ => {}
            }
        }
        false
    })
}

/// Способ исправления подключения кода мимо скана. `#[path]` с именем файла, равным пути модуля по
/// умолчанию, лечит снятие атрибута, но такой модуль остаётся вне скана: инструмент его не видит.
/// Остальные конструкции (`include!`, `macro_rules!`, `mod x;`) добавки не имеют.
const fn import_fix(construct: &[u8]) -> &'static str {
    match construct {
        b"#[path]" => {
            "remove the construct: only generated code is imported; if the file name equals the default path of the module, removing the attribute is enough, but such a module stays outside the scan, and the tool does not see it"
        }
        _ => "remove the construct: only generated code is imported",
    }
}

impl ScanError {
    /// Ошибка разбора без известного места: нет ожидаемого вызова, недопустимый
    /// slug.
    pub(crate) fn parse(file: &str, detail: impl Into<String>) -> Self {
        Self::Parse {
            file: file.to_owned(),
            position: None,
            detail: detail.into(),
        }
    }

    /// Ошибка разбора `syn` с местом из её span (нужен `span-locations`). Если текст файла содержит
    /// `\|`, ошибка получает подсказку: в обычной строке Rust такой экранировки нет, а знак кода `|`
    /// в шаблоне пишется `\|` (решение 70) — сырой строкой или удвоенной чертой. Если в `pattern:` обычная
    /// строка с кавычкой внутри, подсказка другая: кавычку атома пишут в сырой строке или с обратной
    /// чертой.
    pub(crate) fn syntax(file: &str, text: &str, error: &syn::Error) -> Self {
        let start = error.span().start();
        // Без позиции (`line == 0`) место не называется, а не выдумывается.
        let position = (start.line > 0).then_some(Position {
            line: start.line,
            column: start.column + 1,
        });
        Self::Parse {
            file: file.to_owned(),
            position,
            detail: {
                let mut detail = error.to_string();
                if text.contains("\\|") {
                    detail = format!("{detail}; {PIPE_HINT}");
                }
                if pattern_with_inner_quote(text) {
                    detail = format!("{detail}; {QUOTE_HINT}");
                }
                detail
            },
        }
    }

    /// Способ исправления — обязательная подсказка «как чинить». У каждого
    /// варианта она есть по построению, поэтому нарушение без способа
    /// исправления невыразимо.
    #[must_use]
    pub const fn fix(&self) -> &'static str {
        match self {
            Self::Io(_) => "check the path and permissions of the file",
            Self::Parse { .. } => "correct the syntax of the file",
            Self::IdMismatch { .. } => "make the identifier literal equal the file name",
            Self::Bypass { .. } => "reference the constant instead of calling the constructor",
            Self::Import { construct, .. } => import_fix(construct.as_bytes()),
            Self::Anchor { .. } => "correct the anchor id, mode or key",
            Self::Governed { .. } => "name an active decision of the registry in governed_by",
            Self::InlineLink { .. } => {
                "mark the referenced symbol with #[doc_anchor]; if it is not a link (a TOML table name in a code span, for example), write the word without the brackets"
            }
            Self::DeadPattern { .. } => {
                "restore the generated constructor or update the scan pattern"
            }
            Self::Coverage { .. } => "keep exactly one component! record per workspace member",
            Self::ThirdParty { .. } => {
                "keep exactly one third_party! record per direct third-party dependency, and none for a package no member depends on"
            }
            Self::StaleSnapshot { .. } => {
                "regenerate the workspace snapshot: run cargo dacc emit workspace"
            }
        }
    }
}

impl std::fmt::Display for ScanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(m) => write!(f, "i/o: {m} — fix: {}", self.fix()),
            Self::Parse {
                file,
                position,
                detail,
            } => {
                match position {
                    Some(at) => write!(f, "{file}:{}:{}", at.line, at.column)?,
                    None => write!(f, "{file}")?,
                }
                write!(f, ": not parsed: {detail} — fix: {}", self.fix())
            }
            Self::IdMismatch { file, declared, expected } => write!(
                f,
                "{file}: identifier {declared:?} requires the file name {expected}.rs — fix: {}",
                self.fix()
            ),
            Self::Bypass { file, ident } => write!(
                f,
                "{file}: `{ident}` is allowed in generated code only; a reference in the registry is a path to a constant — fix: {}",
                self.fix()
            ),
            Self::Import { file, construct } => write!(
                f,
                "{file}: `{construct}` imports code into the registry crate outside the scan — fix: {}",
                self.fix()
            ),
            Self::Anchor { file, line, detail } => {
                write!(f, "{file}:{line}: code anchor: {detail} — fix: {}", self.fix())
            }
            Self::Governed { file, line, detail } => {
                write!(f, "{file}:{line}: governed_by: {detail} — fix: {}", self.fix())
            }
            Self::InlineLink { file, detail } => {
                write!(f, "{file}: inline link: {detail} — fix: {}", self.fix())
            }
            Self::DeadPattern { ident } => write!(
                f,
                "anti-vacuity: the scan pattern for `{ident}` is dead — its positive control no longer matches — fix: {}",
                self.fix()
            ),
            Self::Coverage { file, detail }
            | Self::ThirdParty { file, detail }
            | Self::StaleSnapshot { file, detail } => {
                write!(f, "{file}: {detail} — fix: {}", self.fix())
            }
        }
    }
}

impl std::error::Error for ScanError {}
