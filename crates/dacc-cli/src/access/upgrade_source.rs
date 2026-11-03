//! Откуда `cargo dacc upgrade` берёт записи и какой диапазон выпусков он выбирает
//! (работа w-upgrade-steps-shipped).
//!
//! По умолчанию — записи, поставляемые с инструментом (`upgrade_steps`): им не нужен ни
//! реестр, ни `dacc.toml`, ни журнал, ни сверка версии, поэтому команда работает в дереве
//! проекта и в каталоге вне репозитория. `--registry` читает записи `<doc>/upgrade` дерева,
//! как раньше: у проекта могут быть свои записи для его потребителей. Без слов диапазона
//! выбор идёт от закрепления дерева (`dacc-work` в `Cargo.lock`) до версии инструмента.
//! Пустой выбор не молчит: у него есть причина, и она названа в ответе.

use crate::work::{usage, Refusal};
use crate::work_upgrade::{in_range, read_upgrades, version_key, UpgradeRecord};
use crate::{git, upgrade_steps, version};
use std::path::{Path, PathBuf};

/// Источник записей ответа; его имя стоит в машинном ответе.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Source {
    /// Записи DACC, вшитые в инструмент.
    Shipped,
    /// Записи `<doc>/upgrade` дерева проекта.
    Registry,
}

impl Source {
    pub(super) fn name(self) -> &'static str {
        match self {
            Source::Shipped => "shipped",
            Source::Registry => "registry",
        }
    }
}

/// Диапазон выпусков (from, to]; без `from` — точное совпадение с `to`, без обоих — все шаги.
pub(super) struct Range {
    pub(super) from: Option<String>,
    pub(super) to: Option<String>,
}

impl Range {
    fn of(from: Option<&str>, to: Option<&str>) -> Range {
        Range {
            from: from.map(str::to_owned),
            to: to.map(str::to_owned),
        }
    }

    /// Название выбора в первой строке ответа: `upgrade 0.6.0 -> 1.1.0`, `upgrade to 1.1.0`.
    pub(super) fn label(&self) -> String {
        match (&self.from, &self.to) {
            (Some(from), Some(to)) => format!("upgrade {from} -> {to}"),
            (None, Some(to)) => format!("upgrade to {to}"),
            _ => "upgrade (all steps)".to_owned(),
        }
    }

    /// Диапазон в причине пустого ответа: `0.6.0 -> 1.1.0`, `1.1.0`.
    fn named(&self) -> String {
        match (&self.from, &self.to) {
            (Some(from), Some(to)) => format!("{from} -> {to}"),
            (None, Some(to)) => to.clone(),
            _ => "the registry".to_owned(),
        }
    }
}

/// Выбор команды: источник, диапазон, записи в нём и, если их нет, причина.
pub(super) struct Chosen {
    pub(super) source: Source,
    pub(super) range: Range,
    pub(super) records: Vec<UpgradeRecord>,
    /// Почему записей нет; у непустого выбора — `None`.
    pub(super) note: Option<String>,
}

impl Chosen {
    fn empty(source: Source, range: Range, note: String) -> Chosen {
        Chosen {
            source,
            range,
            records: Vec::new(),
            note: Some(note),
        }
    }

    /// Записи источника в диапазоне; пустой выбор получает причину от `why`.
    fn select(
        source: Source,
        range: Range,
        all: Vec<UpgradeRecord>,
        why: impl FnOnce(&Range) -> String,
    ) -> Chosen {
        let records: Vec<UpgradeRecord> = all
            .into_iter()
            .filter(|record| in_range(record, range.from.as_deref(), range.to.as_deref()))
            .collect();
        let note = records.is_empty().then(|| why(&range));
        Chosen {
            source,
            range,
            records,
            note,
        }
    }
}

/// Выбирает записи по словам диапазона, как их набрали, и источнику. `words` — набранные слова
/// через пробел: по ним причина называет команду, которую можно повторить.
pub(super) fn choose(
    from: Option<&str>,
    to: Option<&str>,
    registry: bool,
    words: &str,
) -> Result<Chosen, Refusal> {
    if registry {
        from_registry(from, to, words)
    } else {
        Ok(from_shipped(from, to))
    }
}

/// Корень дерева: верхний каталог репозитория, а вне репозитория — текущий каталог. Здесь
/// читается один `Cargo.lock`, поэтому `dacc.toml` и реестр не нужны.
pub(super) fn tree_root() -> PathBuf {
    git::read(Path::new("."), &["rev-parse", "--show-toplevel"])
        .map_or_else(|| PathBuf::from("."), PathBuf::from)
}

fn from_shipped(from: Option<&str>, to: Option<&str>) -> Chosen {
    let tool = version::tool_version();
    let range = if from.is_none() && to.is_none() {
        match pin_to_tool(&tool) {
            Ok(range) => range,
            Err((range, note)) => return Chosen::empty(Source::Shipped, range, note),
        }
    } else {
        Range::of(from, to)
    };
    Chosen::select(Source::Shipped, range, upgrade_steps::shipped(), |range| {
        let named = range.named();
        match &range.to {
            Some(to) if version_key(to) > version_key(&tool) => format!(
                "no upgrade steps for {named}: {to} is newer than the tool (cargo-dacc {tool}); install a cargo-dacc of {to} or newer"
            ),
            _ => format!(
                "no upgrade steps for {named} among those shipped with cargo-dacc {tool}"
            ),
        }
    })
}

/// Диапазон без слов: от закрепления дерева до инструмента. Нет закрепления, оно равно
/// инструменту или новее него — ответ без шагов с названием того, что сравнивалось.
fn pin_to_tool(tool: &str) -> Result<Range, (Range, String)> {
    let pin =
        version::tree_version(&tree_root()).filter(|pin| version::parse_version(pin).is_some());
    let Some(pin) = pin else {
        let note = format!(
            "no upgrade steps: the tree pins no dacc-work (Cargo.lock has no entry for it), so there is no version to move from; the tool is cargo-dacc {tool}; name the range: cargo dacc upgrade <from> <to>"
        );
        return Err((Range::of(None, Some(tool)), note));
    };
    let range = Range::of(Some(&pin), Some(tool));
    match version_key(&pin).cmp(&version_key(tool)) {
        std::cmp::Ordering::Less => Ok(range),
        std::cmp::Ordering::Equal => Err((
            range,
            format!(
                "no upgrade steps: the tree pins dacc-work {pin}, the same as cargo-dacc {tool}, so there is nothing to move to; for a range of your own: cargo dacc upgrade <from> <to>"
            ),
        )),
        std::cmp::Ordering::Greater => Err((
            range,
            format!(
                "no upgrade steps: the tree pins dacc-work {pin}, newer than cargo-dacc {tool}; install a cargo-dacc of {pin} or newer"
            ),
        )),
    }
}

fn from_registry(from: Option<&str>, to: Option<&str>, words: &str) -> Result<Chosen, Refusal> {
    let repo = git::Repo::discover(Path::new("."))
        .map_err(|problem| usage(problem.code, problem.reason))?;
    let dir = repo.config.upgrade_dir();
    let all = read_upgrades(&repo.root.join(&dir))?;
    let range = Range::of(from, to);
    if all.is_empty() {
        let again = if words.is_empty() {
            "cargo dacc upgrade".to_owned()
        } else {
            format!("cargo dacc upgrade {words}")
        };
        let note = format!(
            "no upgrade records in {dir}: this tree has none of its own; the steps of DACC itself come with the tool, without the flag: {again}"
        );
        return Ok(Chosen::empty(Source::Registry, range, note));
    }
    Ok(Chosen::select(Source::Registry, range, all, |range| {
        format!("no upgrade steps in {dir} for {}", range.named())
    }))
}
