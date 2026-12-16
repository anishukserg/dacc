//! Меры правил и их параметры в формате проекции `dacc.rules` (§2, §4).
//!
//! Мера бывает в двух видах одного перечисления [`MeasureOf`]:
//!
//! - [`Measure`] — вид записи реестра: `Copy`, строится в `const`-контексте, строки и списки
//!   — `&'static`, поэтому `pattern: "Rc"` и `scope: &["src/**"]` пишутся литералами;
//! - [`MeasureBuf`] — вид разобранной проекции: владеет строками, потому что их читают из
//!   файла. Его читают макрос, калитка и ручки ослабления.
//!
//! Мост между ними — проекция: [`MeasureOf::kind`] и [`MeasureOf::params`] у любого вида, а
//! [`MeasureBuf::parse`] — обратный разбор с проверкой параметров. Новая мера добавляется
//! вариантом здесь, строкой в [`SCHEMA`](crate::SCHEMA), ветками `to_values` и `assemble`,
//! веткой проверки в `check.rs` и веткой `loosened_by`.

use crate::attr;
use crate::build_scripts;
use crate::edges;
use crate::glob::Scope;
use crate::inventory::Mode;
use crate::marker::check_marker;
use crate::params::{self, MeasureSchema, Value};
use crate::pattern::Pattern;
use std::fmt::Debug;

/// Как мера хранит свои строки и списки.
pub trait Storage {
    /// Строка.
    type Str: AsRef<str> + Clone + Debug + PartialEq + Eq;
    /// Список строк.
    type List: AsRef<[Self::Str]> + Clone + Debug + PartialEq + Eq;
}

/// Хранение записи реестра: ссылки `'static`, мера остаётся `Copy` и строится в `const`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Static;

/// Хранение разобранной проекции: мера владеет строками.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owned;

impl Storage for Static {
    type Str = &'static str;
    type List = &'static [&'static str];
}

impl Storage for Owned {
    type Str = String;
    type List = Vec<String>;
}

/// Что измеряет правило. Вид записи реестра — [`Measure`], вид разобранной проекции —
/// [`MeasureBuf`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum MeasureOf<S: Storage> {
    /// Production-строки файла не выше `limit`; тестовый файл целиком — не выше `test_limit`.
    FileLines {
        /// Предел production-строк обычного файла.
        limit: usize,
        /// Предел всех строк тестового файла.
        test_limit: usize,
    },
    /// Нет файлов `mod.rs`.
    NoModRs,
    /// Нет файлов-частей `part_<буква>.rs`.
    NoPartFiles,
    /// В production-файле нет инлайнового тестового модуля `#[cfg(test)] mod x { … }`.
    TestLocality,
    /// В корне крейта не больше `max` объявлений `pub mod`.
    PubModCount {
        /// Наибольшее допустимое число объявлений.
        max: usize,
    },
    /// Шаблон лексем запрещён вне комментариев и строк в файлах области. Мера файла — число
    /// вхождений: известный долг записывается числом. Синтаксис шаблона — в `pattern.rs`,
    /// области — в `glob.rs`.
    ForbiddenPattern {
        /// Шаблон лексем, например `std::env::var` или `Rc`; варианты через `|`, знак кода — `\|`, строка
        /// в кавычках — атом, значение строкового литерала (`"text"`, `"text"*`, `i"text"`).
        pattern: S::Str,
        /// Шаблоны путей от корня крейта; `!` в начале — исключение.
        scope: S::List,
        /// Не искать в тестовом коде (по определению лексера: `#[cfg(test)]`, `tests/`, …).
        production_only: bool,
    },
    /// У каждого вхождения шаблона лексем в файлах области есть комментарий с пометкой в пределах
    /// `window` строк до и после вхождения, включая его строки. Пометка — подстрока текста
    /// комментария, а не строки; мера файла — число вхождений без пометки, и известный долг
    /// записывается им же. Что считается комментарием и как считается близость — в `marker.rs`.
    MarkerNear {
        /// Шаблон лексем, у которого должна быть пометка, например `unsafe {`; варианты через `|`.
        pattern: S::Str,
        /// Текст пометки, например `SAFETY:`; ищется в тексте комментариев.
        marker: S::Str,
        /// Сколько строк до и после вхождения просматривается; `0` — только строки вхождения.
        window: usize,
        /// Шаблоны путей от корня крейта; `!` в начале — исключение.
        scope: S::List,
        /// Не требовать пометку в тестовом коде (по определению лексера).
        production_only: bool,
    },
    /// Корневой файл крейта несёт внутренний атрибут, равный `attr` токен в токен. Где у
    /// компилятора или clippy есть lint, правило не повторяет его проверку, а требует, чтобы lint
    /// был включён. Области нет: судится один файл члена, корень. Мера файла — 0 или 1, известный
    /// долг записывается единицей на корень. Что считается равенством и почему подчинения нет —
    /// в `attr.rs`.
    RequiredAttr {
        /// Целый внутренний атрибут, например `#![cfg_attr(not(test), deny(clippy::unwrap_used))]`.
        attr: S::Str,
    },
    /// Вхождения шаблона лексем в файлах области сверяются с закреплённым списком: число
    /// вхождений каждого файла записано в `dacc.allow` правила. В режиме `exact` число должно
    /// быть равно закреплённому в обе стороны — новое вхождение и убранное одинаково ошибки; в
    /// режиме `ratchet-down` вхождений не больше закреплённого, а меньше — не ошибка. Закрепление
    /// не долг: исполнителя у него нет и в `debt_capacity` оно не входит. Шаблон, область и
    /// `production_only` те же, что у `ForbiddenPattern`; режим и вердикт — в `inventory.rs`.
    PatternInventory {
        /// Шаблон лексем, например `unsafe {` или `.unwrap(`; варианты через `|`.
        pattern: S::Str,
        /// Шаблоны путей от корня крейта; `!` в начале — исключение.
        scope: S::List,
        /// Не считать вхождения в тестовом коде (по определению лексера).
        production_only: bool,
        /// `exact` или `ratchet-down`.
        mode: S::Str,
    },
    /// У каждого члена снимка рабочего пространства `lints=workspace`: линты берутся из таблицы
    /// рабочего пространства, а не пишутся своими. Мера графа: её судит скан реестра по снимку
    /// (`is_graph`), а не `check_crate`, и у неё нет параметров и области. Известный долг — манифест
    /// члена (путь от корня рабочего пространства, мера 1).
    LintsInherited,
    /// Запрещено ребро зависимости члена `from` от члена `to` рабочего пространства: заданных видов
    /// `kinds` или, если список пуст, любого вида. Мера графа: её судит скан реестра по снимку
    /// (`is_graph`), а не `check_crate`; области нет. Причина `reason` обязательна и непуста.
    /// Известного долга у меры нет: ребро убирают или правило ослабляют ручкой. Параметры и ослабление
    /// — в `edges.rs`.
    BannedEdges {
        /// Член, чья зависимость запрещена, — имя пакета из снимка.
        from: S::Str,
        /// Член, от которого зависеть запрещено.
        to: S::Str,
        /// Виды `normal`, `build`, `dev`; пусто — все.
        kinds: S::List,
        /// Почему ребро запрещено; в сообщении о нарушении.
        reason: S::Str,
    },
    /// Граф членов рабочего пространства по рёбрам зависимостей названных видов `kinds` (пусто —
    /// всех трёх) не имеет цикла. Мера графа: её судит скан реестра по снимку (`is_graph`), а не
    /// `check_crate`; области и долга нет. Виды и ослабление — в `edges.rs`.
    Acyclic {
        /// Виды `normal`, `build`, `dev`, рёбра которых образуют проверяемый граф; пусто — все.
        kinds: S::List,
    },
    /// Build-скрипт разрешён только членам рабочего пространства, названным в `allowed`; у остальных
    /// членов снимка `build=no`. Пустой перечень — build-скриптов нет ни у кого. Мера графа: её судит
    /// скан реестра по снимку (`is_graph`), а не `check_crate`; области и долга нет — перечень сам
    /// есть перечень разрешений. Имена и ослабление — в `build_scripts.rs`.
    BuildScripts {
        /// Имена пакетов членов, у которых build-скрипт разрешён.
        allowed: S::List,
    },
    /// Размер файла в байтах не больше `limit`. Считается весь файл как лежит на диске — с
    /// комментариями, тестовым кодом и тестовыми файлами: байты нужны там, где важен размер (бюджет
    /// чтения, блоб), и разбор токенов им не нужен. Тестовые файлы другим пределом отделяются
    /// областью правила. Мера файла — его размер, известный долг записывается им же. Отдельная
    /// мера, а не параметр `FileLines`: у файла одна мера на правило, а долг в строках и в байтах —
    /// разные числа.
    FileBytes {
        /// Наибольший размер файла в байтах.
        limit: usize,
    },
    /// Нет файлов `part_<цифры>.rs`: нумерованный счётчик вместо смысла в имени. Разрешённые
    /// каталоги, например `*_hardening_tests/`, — исключения области правила
    /// (`reach.rs`), а не параметр меры; `part_<буква>.rs` судит `NoPartFiles`.
    NoNumberedParts,
}

/// Мера в виде записи реестра.
pub type Measure = MeasureOf<Static>;

/// Мера в виде разобранной проекции.
pub type MeasureBuf = MeasureOf<Owned>;

impl<S: Storage> MeasureOf<S> {
    /// Строка схемы меры; единственное место, где вариант назван именем проекции.
    pub(crate) const fn schema(&self) -> &'static MeasureSchema {
        match self {
            MeasureOf::FileLines { .. } => &params::FILE_LINES,
            MeasureOf::NoModRs => &params::NO_MOD_RS,
            MeasureOf::NoPartFiles => &params::NO_PART_FILES,
            MeasureOf::TestLocality => &params::TEST_LOCALITY,
            MeasureOf::PubModCount { .. } => &params::PUB_MOD_COUNT,
            MeasureOf::ForbiddenPattern { .. } => &params::FORBIDDEN_PATTERN,
            MeasureOf::MarkerNear { .. } => &params::MARKER_NEAR,
            MeasureOf::RequiredAttr { .. } => &params::REQUIRED_ATTR,
            MeasureOf::PatternInventory { .. } => &params::PATTERN_INVENTORY,
            MeasureOf::LintsInherited => &params::LINTS_INHERITED,
            MeasureOf::BannedEdges { .. } => &params::BANNED_EDGES,
            MeasureOf::Acyclic { .. } => &params::ACYCLIC,
            MeasureOf::BuildScripts { .. } => &params::BUILD_SCRIPTS,
            MeasureOf::FileBytes { .. } => &params::FILE_BYTES,
            MeasureOf::NoNumberedParts => &params::NO_NUMBERED_PARTS,
        }
    }

    /// Имя меры в проекции: `file-lines`, `no-mod-rs`, `no-part-files`, `test-locality`,
    /// `pub-mod-count`, `forbidden-pattern`, `marker-near`, `required-attr`, `pattern-inventory`,
    /// `lints-inherited`, `banned-edges`, `file-bytes`, `no-numbered-parts`.
    pub const fn kind(&self) -> &'static str {
        self.schema().kind
    }

    /// Значения параметров в порядке схемы.
    pub(crate) fn to_values(&self) -> Vec<Value> {
        match self {
            MeasureOf::FileLines { limit, test_limit } => {
                vec![Value::Num(*limit), Value::Num(*test_limit)]
            }
            MeasureOf::NoModRs
            | MeasureOf::NoPartFiles
            | MeasureOf::NoNumberedParts
            | MeasureOf::TestLocality
            | MeasureOf::LintsInherited => Vec::new(),
            MeasureOf::PubModCount { max } => vec![Value::Num(*max)],
            MeasureOf::ForbiddenPattern {
                pattern,
                scope,
                production_only,
            } => vec![
                Value::Text(pattern.as_ref().to_owned()),
                Value::List(
                    scope
                        .as_ref()
                        .iter()
                        .map(|g| g.as_ref().to_owned())
                        .collect(),
                ),
                Value::Flag(*production_only),
            ],
            MeasureOf::MarkerNear {
                pattern,
                marker,
                window,
                scope,
                production_only,
            } => vec![
                Value::Text(pattern.as_ref().to_owned()),
                Value::Text(marker.as_ref().to_owned()),
                Value::Num(*window),
                Value::List(
                    scope
                        .as_ref()
                        .iter()
                        .map(|g| g.as_ref().to_owned())
                        .collect(),
                ),
                Value::Flag(*production_only),
            ],
            MeasureOf::RequiredAttr { attr } => vec![Value::Text(attr.as_ref().to_owned())],
            MeasureOf::BannedEdges {
                from,
                to,
                kinds,
                reason,
            } => vec![
                Value::Text(from.as_ref().to_owned()),
                Value::Text(to.as_ref().to_owned()),
                Value::List(
                    kinds
                        .as_ref()
                        .iter()
                        .map(|k| k.as_ref().to_owned())
                        .collect(),
                ),
                Value::Text(reason.as_ref().to_owned()),
            ],
            MeasureOf::BuildScripts { allowed } => vec![Value::List(
                allowed
                    .as_ref()
                    .iter()
                    .map(|name| name.as_ref().to_owned())
                    .collect(),
            )],
            MeasureOf::Acyclic { kinds } => vec![Value::List(
                kinds
                    .as_ref()
                    .iter()
                    .map(|k| k.as_ref().to_owned())
                    .collect(),
            )],
            MeasureOf::PatternInventory {
                pattern,
                scope,
                production_only,
                mode,
            } => vec![
                Value::Text(pattern.as_ref().to_owned()),
                Value::List(
                    scope
                        .as_ref()
                        .iter()
                        .map(|g| g.as_ref().to_owned())
                        .collect(),
                ),
                Value::Flag(*production_only),
                Value::Text(mode.as_ref().to_owned()),
            ],
            MeasureOf::FileBytes { limit } => vec![Value::Num(*limit)],
        }
    }

    /// Область меры — шаблоны путей в том виде, как они записаны (`!` в начале — исключение);
    /// `None` у мер без области. Калитка называет область в отказе о правиле, которое не
    /// выбирает ни одного файла.
    pub fn scope(&self) -> Option<Vec<&str>> {
        match self {
            MeasureOf::ForbiddenPattern { scope, .. }
            | MeasureOf::MarkerNear { scope, .. }
            | MeasureOf::PatternInventory { scope, .. } => {
                Some(scope.as_ref().iter().map(AsRef::as_ref).collect())
            }
            MeasureOf::FileLines { .. }
            | MeasureOf::NoModRs
            | MeasureOf::NoPartFiles
            | MeasureOf::TestLocality
            | MeasureOf::PubModCount { .. }
            | MeasureOf::RequiredAttr { .. }
            | MeasureOf::LintsInherited
            | MeasureOf::BannedEdges { .. }
            | MeasureOf::Acyclic { .. }
            | MeasureOf::BuildScripts { .. }
            | MeasureOf::FileBytes { .. }
            | MeasureOf::NoNumberedParts => None,
        }
    }

    /// Мера судит граф рабочего пространства: её судит скан реестра по снимку
    /// `workspace.tsv` при компиляции реестра (решение 68), а `check_crate` правило пропускает —
    /// крейт видит только себя. Запись долга такого правила называет манифест члена, а не файл
    /// крейта.
    pub const fn is_graph(&self) -> bool {
        matches!(
            self,
            MeasureOf::LintsInherited
                | MeasureOf::BannedEdges { .. }
                | MeasureOf::Acyclic { .. }
                | MeasureOf::BuildScripts { .. }
        )
    }

    /// Параметры в формате проекции: `limit=500,test_limit=1000`, `max=22`,
    /// `pattern=Rc,scope=src/**,production_only=true`, `pattern=unsafe {,marker=SAFETY:,window=2,
    /// scope=src/**,production_only=true`, `attr=#![forbid(unsafe_code)]` (в одну строку),
    /// `pattern=unsafe {,scope=src/**,production_only=true,mode=exact`; у мер без параметров —
    /// пустая строка. Варианты шаблона пишутся как есть (`pattern=.unwrap( | .expect(,…`), а `\|`
    /// шаблона — с удвоенной чертой (`pattern=a \\|\\| b,…`), как любая `\` в тексте.
    pub fn params(&self) -> String {
        self.schema().render(&self.to_values())
    }

    /// Разобранный вид меры: тот же путь, что у записи реестра через проекцию в макрос.
    /// # Errors
    /// Параметры негодны: шаблон или область не разбираются.
    pub fn to_buf(&self) -> Result<MeasureBuf, String> {
        MeasureBuf::parse(self.kind(), &self.params())
    }
}

impl MeasureOf<Owned> {
    /// Разбор имени меры и её параметров, строгий.
    /// # Errors
    /// Имя меры неизвестно; ключ неизвестный, повторный или пропущенный; значение не своего
    /// типа; параметры лишние; шаблон или область негодны, ошибка называет параметр.
    pub fn parse(kind: &str, params: &str) -> Result<MeasureBuf, String> {
        let schema =
            MeasureSchema::by_kind(kind).ok_or_else(|| format!("unknown measure `{kind}`"))?;
        let measure = Self::assemble(schema, &schema.parse(params)?)?;
        measure.validate()?;
        Ok(measure)
    }

    /// Собирает меру из значений в порядке схемы.
    fn assemble(schema: &MeasureSchema, values: &[Value]) -> Result<MeasureBuf, String> {
        match (schema.kind, values) {
            ("file-lines", [Value::Num(limit), Value::Num(test_limit)]) => {
                Ok(MeasureOf::FileLines {
                    limit: *limit,
                    test_limit: *test_limit,
                })
            }
            ("no-mod-rs", []) => Ok(MeasureOf::NoModRs),
            ("no-part-files", []) => Ok(MeasureOf::NoPartFiles),
            ("no-numbered-parts", []) => Ok(MeasureOf::NoNumberedParts),
            ("test-locality", []) => Ok(MeasureOf::TestLocality),
            ("pub-mod-count", [Value::Num(max)]) => Ok(MeasureOf::PubModCount { max: *max }),
            (
                "forbidden-pattern",
                [Value::Text(pattern), Value::List(scope), Value::Flag(production_only)],
            ) => Ok(MeasureOf::ForbiddenPattern {
                pattern: pattern.clone(),
                scope: scope.clone(),
                production_only: *production_only,
            }),
            (
                "marker-near",
                [Value::Text(pattern), Value::Text(marker), Value::Num(window), Value::List(scope), Value::Flag(production_only)],
            ) => Ok(MeasureOf::MarkerNear {
                pattern: pattern.clone(),
                marker: marker.clone(),
                window: *window,
                scope: scope.clone(),
                production_only: *production_only,
            }),
            ("required-attr", [Value::Text(attr)]) => Ok(MeasureOf::RequiredAttr { attr: attr.clone() }),
            (
                "pattern-inventory",
                [Value::Text(pattern), Value::List(scope), Value::Flag(production_only), Value::Text(mode)],
            ) => Ok(MeasureOf::PatternInventory {
                pattern: pattern.clone(),
                scope: scope.clone(),
                production_only: *production_only,
                mode: mode.clone(),
            }),
            ("lints-inherited", []) => Ok(MeasureOf::LintsInherited),
            ("acyclic", [Value::List(kinds)]) => Ok(MeasureOf::Acyclic {
                kinds: kinds.clone(),
            }),
            ("build-scripts", [Value::List(allowed)]) => Ok(MeasureOf::BuildScripts {
                allowed: allowed.clone(),
            }),
            (
                "banned-edges",
                [Value::Text(from), Value::Text(to), Value::List(kinds), Value::Text(reason)],
            ) => Ok(MeasureOf::BannedEdges {
                from: from.clone(),
                to: to.clone(),
                kinds: kinds.clone(),
                reason: reason.clone(),
            }),
            ("file-bytes", [Value::Num(limit)]) => Ok(MeasureOf::FileBytes { limit: *limit }),
            (kind, _) => Err(format!(
                "measure `{kind}` cannot be built from its parameters: the schema and the measure disagree"
            )),
        }
    }

    /// Проверка параметров, которую не выразить типом: шаблон лексем, пометка, область и атрибут
    /// разбираются. Её делают и разбор проекции, и проверка крейта: собранное руками правило не
    /// обходит её.
    /// # Errors
    /// Шаблон, пометка, область или атрибут не разбираются; ошибка называет параметр.
    pub fn validate(&self) -> Result<(), String> {
        match self {
            MeasureOf::ForbiddenPattern { pattern, scope, .. } => {
                Pattern::parse(pattern).map_err(|e| format!("parameter `pattern`: {e}"))?;
                Scope::parse(scope).map_err(|e| format!("parameter `scope`: {e}"))?;
            }
            MeasureOf::MarkerNear {
                pattern,
                marker,
                scope,
                ..
            } => {
                Pattern::parse(pattern).map_err(|e| format!("parameter `pattern`: {e}"))?;
                check_marker(marker).map_err(|e| format!("parameter `marker`: {e}"))?;
                Scope::parse(scope).map_err(|e| format!("parameter `scope`: {e}"))?;
            }
            MeasureOf::RequiredAttr { attr } => {
                attr::parse(attr).map_err(|e| format!("parameter `attr`: {e}"))?;
            }
            MeasureOf::PatternInventory {
                pattern,
                scope,
                mode,
                ..
            } => {
                Pattern::parse(pattern).map_err(|e| format!("parameter `pattern`: {e}"))?;
                Scope::parse(scope).map_err(|e| format!("parameter `scope`: {e}"))?;
                Mode::parse(mode).map_err(|e| format!("parameter `mode`: {e}"))?;
            }
            MeasureOf::FileLines { .. }
            | MeasureOf::NoModRs
            | MeasureOf::NoPartFiles
            | MeasureOf::NoNumberedParts
            | MeasureOf::TestLocality
            | MeasureOf::PubModCount { .. }
            | MeasureOf::LintsInherited
            | MeasureOf::FileBytes { .. } => {}
            MeasureOf::BannedEdges {
                from,
                to,
                kinds,
                reason,
            } => edges::check(from, to, kinds, reason)?,
            MeasureOf::Acyclic { kinds } => edges::check_kinds(kinds)?,
            MeasureOf::BuildScripts { allowed } => build_scripts::check(allowed)?,
        }
        Ok(())
    }
}
