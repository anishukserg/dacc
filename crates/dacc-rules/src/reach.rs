//! Охват правила: в каких членах и в каких файлах оно действует (работа w-rule-scope, ADR-2026-068).
//!
//! Охват — два необязательных поля правила, а не параметры меры:
//!
//! - `members` — имена пакетов из снимка рабочего пространства; пусто — все члены. Годится любой
//!   мере, что судит крейт. Имя своего члена крейт получает у вызывающего: макрос берёт его у cargo
//!   (`CARGO_PKG_NAME`), калитка — из снимка;
//! - `scope` — шаблоны путей от каталога члена, тот же язык и тот же [`Scoped`], что у мер с
//!   шаблоном; пусто — все файлы. Нужен мерам без собственной области: `FileLines`, `FileBytes`,
//!   `NoModRs`, `NoPartFiles`, `NoNumberedParts`, `TestLocality`. У `ForbiddenPattern`,
//!   `MarkerNear` и `PatternInventory` область — параметр меры, у `PubModCount` и `RequiredAttr`
//!   судится один корень крейта, и выбирать в нём нечего.
//!
//! Почему не параметры меры. Запись `Measure::FileLines { limit, test_limit }` — литерал структуры:
//! лишнее поле ломает каждую запись реестра, а в литерале нельзя пропустить поле. Поля правила
//! макрос `rule!` заполняет пустыми сам, поэтому прежняя запись собирается как раньше. В проекции
//! `dacc.rules` охват стоит в колонке параметров после параметров меры (`members=a;b,scope=src/**`);
//! правило без охвата пишется побайтно как прежде, а прежний инструмент читает новый охват как
//! неизвестный параметр и отказывает.
//!
//! Правила судят независимо: файл под двумя правилами обязан удовлетворять обоим. Область «все
//! файлы, кроме каталога» пишется `["**", "!src/query/**"]`.
//!
//! Третье поле того же рода — `tests` (работа w-rule-test-paths, решение 68): шаблоны путей, которые
//! правило считает тестами вдобавок к встроенным (каталог `tests/`, `tests.rs`, `*_tests.rs`).
//! Встроенная классификация не знает раскладки `tests_*.rs`, `test_*.rs` и `*_tests/`, а решает ли
//! имя файла, что он тестовый, — вопрос проекта, а не инструмента. Язык шаблонов тот же, но только
//! включающие: поле лишь прибавляет к встроенному, и исключение `!` не имело бы ясного смысла — оно
//! отказывает. Классификация своя у каждого правила: два правила могут судить один файл по-разному.
//! Поле принимают только меры, которые различают тесты (`tests_refusal`): остальные отказывают, а
//! не молчат.

use crate::glob::Scope;
use crate::judge::Scoped;
use crate::measure::{MeasureBuf, MeasureOf};
use crate::params;
use crate::project::Rule;
use crate::scan::{test_path, Parsed};

/// Какие ключи охвата принимает мера.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Takes {
    /// Мера судит не крейт (граф рабочего пространства): ни членов, ни области.
    Nothing,
    /// Члены; область — собственный параметр меры.
    OwnScope,
    /// Члены; мера судит один корень крейта.
    RootOnly,
    /// Члены и область.
    Files,
}

/// Что принимает мера с именем `kind`. Перечень закрыт: мера, которой в нём нет, охвата не берёт —
/// отказ, а не молчаливое отсутствие эффекта.
fn takes(kind: &str) -> Takes {
    match kind {
        "file-lines" | "file-bytes" | "no-mod-rs" | "no-part-files" | "no-numbered-parts"
        | "test-locality" => Takes::Files,
        "forbidden-pattern" | "marker-near" | "pattern-inventory" => Takes::OwnScope,
        "pub-mod-count" | "required-attr" => Takes::RootOnly,
        _ => Takes::Nothing,
    }
}

/// Колонка параметров строки проекции, разделённая на параметры меры и поля правила.
pub(crate) struct Fields {
    /// Параметры меры без ключей правила, как их читает `MeasureBuf::parse`.
    pub measure: String,
    /// Значение ключа `members`; пусто — ключа нет.
    pub members: Vec<String>,
    /// Значение ключа `scope` у меры без собственной области; пусто — ключа нет.
    pub scope: Vec<String>,
    /// Значение ключа `tests`; пусто — ключа нет.
    pub tests: Vec<String>,
}

/// Колонка параметров строки проекции без ключей правила и сами ключи. Ключ `scope` у мер с
/// собственной областью остаётся параметром меры.
pub(crate) fn split(kind: &str, text: &str) -> Result<Fields, String> {
    let own_scope = takes(kind) == Takes::OwnScope;
    let (mut measure, mut members, mut scope, mut tests) = (Vec::new(), None, None, None);
    for part in params::split_params(text) {
        if let Some(raw) = part.strip_prefix("members=") {
            take(&mut members, "members", raw)?;
        } else if let Some(raw) = part.strip_prefix("scope=").filter(|_| !own_scope) {
            take(&mut scope, "scope", raw)?;
        } else if let Some(raw) = part.strip_prefix("tests=") {
            take(&mut tests, "tests", raw)?;
        } else {
            measure.push(part);
        }
    }
    Ok(Fields {
        measure: measure.join(","),
        members: members.unwrap_or_default(),
        scope: scope.unwrap_or_default(),
        tests: tests.unwrap_or_default(),
    })
}

/// Значение ключа правила. Пустое значение не пишется: пустое поле — отсутствие ключа, и у него
/// одна запись.
fn take(slot: &mut Option<Vec<String>>, key: &str, raw: &str) -> Result<(), String> {
    if slot.is_some() {
        return Err(format!("duplicate parameter `{key}`"));
    }
    if raw.is_empty() {
        let meaning = if key == "tests" {
            "to add no test paths"
        } else {
            "to mean all"
        };
        return Err(format!(
            "parameter `{key}` is empty — leave it out {meaning}"
        ));
    }
    *slot = Some(params::parse_list(key, raw)?);
    Ok(())
}

/// Ключи правила для проекции: после параметров меры, сначала члены, затем область, затем тестовые
/// пути.
pub(crate) fn render(rule: &Rule) -> Vec<String> {
    let mut out = Vec::new();
    if !rule.members.is_empty() {
        out.push(format!("members={}", params::render_list(&rule.members)));
    }
    if !rule.scope.is_empty() {
        out.push(format!("scope={}", params::render_list(&rule.scope)));
    }
    if !rule.tests.is_empty() {
        out.push(format!("tests={}", params::render_list(&rule.tests)));
    }
    out
}

/// Поля правила годятся его мере: охват (члены и область) и тестовые пути.
pub(crate) fn validate(rule: &Rule) -> Result<(), String> {
    validate_reach(rule.measure.kind(), &rule.members, &rule.scope)?;
    validate_tests(&rule.measure, &rule.tests)
}

/// Охват годится мере `kind`: члены названы допустимо, область разобрана и принадлежит мере.
fn validate_reach(kind: &str, members: &[String], scope: &[String]) -> Result<(), String> {
    let takes = takes(kind);
    if !members.is_empty() {
        if takes == Takes::Nothing {
            return Err(format!(
                "parameter `members`: the measure `{kind}` is not judged per crate, so it takes no members"
            ));
        }
        check_members(members).map_err(|error| format!("parameter `members`: {error}"))?;
    }
    if scope.is_empty() {
        return Ok(());
    }
    match takes {
        Takes::Files => Scope::parse(scope)
            .map(|_| ())
            .map_err(|error| format!("parameter `scope`: {error}")),
        Takes::OwnScope => Err(format!(
            "parameter `scope`: the measure `{kind}` has its own `scope` parameter — write the scope there"
        )),
        Takes::RootOnly => Err(format!(
            "parameter `scope`: the measure `{kind}` judges only the crate root, so there is nothing to select — limit it with `members`"
        )),
        Takes::Nothing => Err(format!(
            "parameter `scope`: the measure `{kind}` is not judged per crate, so it takes no scope"
        )),
    }
}

/// Почему мера не берёт поле `tests`; `None` — берёт. Перечень закрыт: поле нужно мере, которая
/// различает тестовые и производственные файлы, — предел строк (тестовый предел) и
/// `TestLocality`, — и мере с шаблоном, которая тестовый код пропускает (`production_only`). Мера,
/// которой в перечне нет, поля не берёт: поле, которое ничего не меняет, — отказ, а не молчание.
fn tests_refusal(measure: &MeasureBuf) -> Option<String> {
    let kind = measure.kind();
    match measure {
        MeasureOf::FileLines { .. } | MeasureOf::TestLocality => None,
        MeasureOf::ForbiddenPattern {
            production_only, ..
        }
        | MeasureOf::MarkerNear {
            production_only, ..
        }
        | MeasureOf::PatternInventory {
            production_only, ..
        } => (!production_only).then(|| {
            format!(
                "the measure `{kind}` searches test code too (`production_only` is false), so test paths would change nothing — set `production_only=true` or leave `tests` out"
            )
        }),
        _ => Some(format!(
            "the measure `{kind}` does not tell test files from production files, so it takes no test paths"
        )),
    }
}

/// Тестовые пути годятся мере: она их берёт, шаблоны только включающие и разбираются.
fn validate_tests(measure: &MeasureBuf, tests: &[String]) -> Result<(), String> {
    if tests.is_empty() {
        return Ok(());
    }
    if let Some(refusal) = tests_refusal(measure) {
        return Err(format!("parameter `tests`: {refusal}"));
    }
    if let Some(glob) = tests.iter().find(|glob| glob.starts_with('!')) {
        return Err(format!(
            "parameter `tests`: `{glob}` is an exclusion — the field only adds to the built-in test paths, so write include globs only"
        ));
    }
    Scope::parse(tests)
        .map(|_| ())
        .map_err(|error| format!("parameter `tests`: {error}"))
}

/// Имя члена — имя пакета cargo: буквы, цифры, `-` и `_`; имя не повторяется.
fn check_members(members: &[String]) -> Result<(), String> {
    for (index, name) in members.iter().enumerate() {
        let valid = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid {
            return Err(format!(
                "`{name}` is not a member name (a package name: letters, digits, `-` and `_`)"
            ));
        }
        if members[..index].contains(name) {
            return Err(format!("`{name}` is named twice"));
        }
    }
    Ok(())
}

/// Охват и тестовые пути правила, разобранные раз на крейт: действует ли правило в этом члене,
/// какие файлы выбирает и какие считает тестовыми.
pub(crate) struct Reach {
    applies: bool,
    scoped: Option<Scoped>,
    restricted: bool,
    /// Тестовые пути правила вдобавок к встроенным; `None` — поля нет.
    tests: Option<Scope>,
}

impl Reach {
    /// Охват и тестовые пути правила `rule` в члене `member`. Ошибка — готовое сообщение вердикта:
    /// негодный охват, негодные тестовые пути и правило с членами, которое не знает имени крейта
    /// (молчать здесь нельзя: правило с членами без имени либо судило бы все крейты, либо не судило
    /// бы ни одного).
    pub(crate) fn compile(rule: &Rule, member: Option<&str>) -> Result<Reach, String> {
        validate_reach(rule.measure.kind(), &rule.members, &rule.scope).map_err(|error| {
            format!("invalid reach ({error}) — fix the members or the scope of the rule")
        })?;
        validate_tests(&rule.measure, &rule.tests)
            .map_err(|error| format!("invalid tests ({error}) — fix the test paths of the rule"))?;
        let applies = if rule.members.is_empty() {
            true
        } else {
            let name = member.ok_or_else(|| {
                "the rule is limited to members, and the name of this crate is unknown — call check_member with the member name"
                    .to_owned()
            })?;
            rule.members.iter().any(|m| m == name)
        };
        let scoped = if rule.scope.is_empty() {
            None
        } else {
            Some(Scoped::new(&rule.scope, false)?)
        };
        let tests = if rule.tests.is_empty() {
            None
        } else {
            Some(Scope::parse(&rule.tests)?)
        };
        Ok(Reach {
            applies,
            scoped,
            restricted: !rule.members.is_empty() || !rule.scope.is_empty(),
            tests,
        })
    }

    /// Тестовый ли файл `rel` (от каталога крейта) для этого правила: встроенная классификация по
    /// пути либо шаблон поля `tests`. Целиком тестовый файл (`#![cfg(test)]`) и инлайновые тестовые
    /// модули судит разбор, а не путь.
    pub(crate) fn is_test_path(&self, rel: &str) -> bool {
        test_path(rel) || self.tests.as_ref().is_some_and(|tests| tests.contains(rel))
    }

    /// Правило действует в этом члене.
    pub(crate) fn applies(&self) -> bool {
        self.applies
    }

    /// Правило сужено членами или областью: счёт его файлов нужен калитке.
    pub(crate) fn restricted(&self) -> bool {
        self.restricted
    }

    /// Файл `rel` (от каталога крейта) попадает под правило: оно действует в этом члене, и файл в
    /// области, если область задана.
    pub(crate) fn sees(&self, rel: &str, test_path: bool, file: &Parsed<'_>) -> bool {
        self.applies
            && self
                .scoped
                .as_ref()
                .is_none_or(|scoped| scoped.sees(rel, test_path, file))
    }
}
