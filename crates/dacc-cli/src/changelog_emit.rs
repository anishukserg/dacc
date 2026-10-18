//! Раздел Upgrade notes в CHANGELOG.md порождается из записей `upgrade!` (работа
//! w-upgrade-notes-generated, заявка i-changelog-upgrade-notes):
//! `cargo dacc emit changelog [--check]`.
//!
//! Генератор владеет только размеченными блоками. Между строкой
//! `<!-- dacc:upgrade-notes <версия> -->` и строкой `<!-- /dacc:upgrade-notes -->`
//! (метки с начала строки) лежат пункты `` - `subject`: how `` записей этого
//! выпуска — `to` записи равно версии метки. Пункт переносится жадно по слову до
//! 80 знаков, продолжение — с отступом в два пробела; записи выпуска идут по
//! имени файла. Всё вне блоков — рукописная проза: генератор её не читает и не
//! пишет. Тот же вывод шага печатал `cargo dacc upgrade`, а руками или скриптом
//! его оборачивали по 80 знаков; теперь это делает генератор, и перенос не
//! расходится с реестром.
//!
//! Решения о границах:
//!
//! - выпуск записей без блока — отказ `changelog-block` с версией и
//!   исправлением (добавить раздел выпуска с метками): генератор не создаёт
//!   разделов, потому что заголовок и дата выпуска — проза;
//! - выпуски старше самого старого размеченного блока — рукописная история до
//!   генератора (в DACC это 0.4.0–0.6.0), их записи не судятся; выпуск новее
//!   самого старого блока обязан иметь свой;
//! - нет CHANGELOG.md или в нём нет ни одной метки — у проверки нет предмета,
//!   проект, не заводивший блоки, ничего не получает и ни в чём не отказан;
//! - метки, которые нельзя разобрать (незакрытая, лишняя закрывающая, вложенная,
//!   повторная для той же версии, без версии), — тот же код `changelog-block` с
//!   номером строки.
//!
//! Нижний слой — [`fresh`]: чистая функция дерева. `emit changelog`, шаг калитки
//! `changelog`, перепорождение коммита и `status` вызывают её и сравнивают.

use crate::code::{self, Code};
use crate::config::Config;
use crate::work::{refused, usage, Refusal};
use crate::work_upgrade::{read_upgrades, version_key, UpgradeRecord};
use std::fs;
use std::path::Path;

/// Имя файла от корня дерева.
pub(crate) const FILE: &str = "CHANGELOG.md";

/// Метка открытия блока без версии и её хвост; версия — между ними.
const OPEN_PREFIX: &str = "<!-- dacc:upgrade-notes ";
const OPEN_SUFFIX: &str = " -->";

/// Метка закрытия блока.
const CLOSE: &str = "<!-- /dacc:upgrade-notes -->";

/// Ширина строки пункта в знаках, отступ продолжения входит в неё.
const WIDTH: usize = 80;

/// Отступ строк продолжения пункта.
const INDENT: &str = "  ";

/// Причина, по которой порождение не удалось: код и текст отказа.
pub(crate) type Problem = (Code, String);

/// Файл и его свежее порождение.
pub(crate) struct Notes {
    /// Текст файла в дереве.
    pub(crate) current: String,
    /// Текст файла с блоками, порождёнными из записей.
    pub(crate) fresh: String,
}

impl Notes {
    /// Файл расходится с порождением.
    pub(crate) fn stale(&self) -> bool {
        self.current != self.fresh
    }
}

/// Размеченный блок: версия метки и границы содержимого в байтах (от начала
/// строки после метки открытия до начала строки метки закрытия).
struct Block {
    version: String,
    start: usize,
    end: usize,
}

/// Блоки файла по порядку. Метка, похожая на нашу, но негодная, — ошибка с
/// номером строки: опечатка в метке не должна тихо выключать проверку.
fn blocks(text: &str) -> Result<Vec<Block>, String> {
    let mut found: Vec<Block> = Vec::new();
    // Версия, начало содержимого и номер строки открытой метки.
    let mut open: Option<(String, usize, usize)> = None;
    let mut offset = 0;
    for (index, raw) in text.split_inclusive('\n').enumerate() {
        let number = index + 1;
        let line = raw.trim_end();
        let next = offset + raw.len();
        if line.starts_with("<!-- dacc:upgrade-notes") {
            let version = line
                .strip_prefix(OPEN_PREFIX)
                .and_then(|rest| rest.strip_suffix(OPEN_SUFFIX))
                .filter(|version| !version.is_empty() && !version.contains(char::is_whitespace))
                .ok_or_else(|| {
                    format!(
                        "line {number}: a malformed opening marker, expected `{OPEN_PREFIX}<version>{OPEN_SUFFIX}`"
                    )
                })?;
            if let Some((outer, _, at)) = &open {
                return Err(format!(
                    "line {number}: the block of {version} opens inside the block of {outer} (line {at})"
                ));
            }
            if found.iter().any(|block| block.version == version) {
                return Err(format!("line {number}: a second block for {version}"));
            }
            open = Some((version.to_owned(), next, number));
        } else if line.starts_with("<!-- /dacc:upgrade-notes") {
            if line != CLOSE {
                return Err(format!(
                    "line {number}: a malformed closing marker, expected `{CLOSE}`"
                ));
            }
            let (version, start, _) = open
                .take()
                .ok_or_else(|| format!("line {number}: a closing marker with no opening one"))?;
            found.push(Block {
                version,
                start,
                end: offset,
            });
        }
        offset = next;
    }
    match open {
        Some((version, _, at)) => Err(format!("line {at}: the block of {version} is never closed")),
        None => Ok(found),
    }
}

/// Пункт заметок `` - `subject`: how ``, перенесённый жадно по слову: слово
/// переходит на следующую строку, когда строка вместе с ним длиннее `WIDTH`
/// знаков; слово длиннее строки остаётся целым. Пробельные цепочки сжимаются.
fn item(subject: &str, how: &str) -> String {
    let text = format!("- `{subject}`: {how}");
    let mut out = String::new();
    let mut width = 0;
    for word in text.split_whitespace() {
        let length = word.chars().count();
        if width == 0 {
            width = length;
        } else if width + 1 + length > WIDTH {
            out.push('\n');
            out.push_str(INDENT);
            width = INDENT.len() + length;
        } else {
            out.push(' ');
            width += 1 + length;
        }
        out.push_str(word);
    }
    out.push('\n');
    out
}

/// Первая запись выпуска, которому нужен блок, а блока нет: записи упорядочены
/// по версии, поэтому это самый старый такой выпуск. Выпуски старше самого
/// старого блока — история, её не судят.
fn require_blocks(records: &[UpgradeRecord], marked: &[Block]) -> Result<(), Problem> {
    let Some(oldest) = marked.iter().map(|block| version_key(&block.version)).min() else {
        return Ok(());
    };
    let absent = records
        .iter()
        .find(|record| {
            version_key(&record.to) >= oldest
                && marked.iter().all(|block| block.version != record.to)
        })
        .map(|record| record.to.as_str());
    let Some(version) = absent else {
        return Ok(());
    };
    let count = records.iter().filter(|record| record.to == version).count();
    Err((
        code::CHANGELOG_BLOCK,
        format!(
            "{FILE} has no block for {version} ({count} upgrade! records go to it): add its release section with the lines `{OPEN_PREFIX}{version}{OPEN_SUFFIX}` and `{CLOSE}`, then run cargo dacc emit changelog"
        ),
    ))
}

/// Свежее порождение CHANGELOG.md дерева `tree`; `None` — у проверки нет
/// предмета (нет файла или в нём нет меток).
pub(crate) fn fresh(tree: &Path, config: &Config) -> Result<Option<Notes>, Problem> {
    let path = tree.join(FILE);
    if !path.is_file() {
        return Ok(None);
    }
    let current = fs::read_to_string(&path)
        .map_err(|error| (code::FILE_NOT_READ, format!("{FILE} not read: {error}")))?;
    let marked =
        blocks(&current).map_err(|detail| (code::CHANGELOG_BLOCK, format!("{FILE}: {detail}")))?;
    if marked.is_empty() {
        return Ok(None);
    }
    let dir = tree.join(config.upgrade_dir());
    let records =
        read_upgrades(&dir).map_err(|refusal| (refusal.code(), refusal.reason().to_owned()))?;
    require_blocks(&records, &marked)?;
    let fresh = rebuild(&current, &marked, |version| {
        records
            .iter()
            .filter(|record| record.to == version)
            .map(|record| item(&record.subject, &record.how))
            .collect()
    });
    Ok(Some(Notes { current, fresh }))
}

/// Текст файла, где содержимое каждого блока заменено тем, что даёт `content`
/// по версии блока; всё вне блоков и сами метки остаются как были.
fn rebuild(text: &str, marked: &[Block], content: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for block in marked {
        out.push_str(text.get(at..block.start).unwrap_or_default());
        out.push_str(&content(&block.version));
        at = block.end;
    }
    out.push_str(text.get(at..).unwrap_or_default());
    out
}

/// Текст без содержимого размеченных блоков: метки остаются, блоки пусты.
/// Привязка проверки к дереву сравнивает так два состояния файла
/// ([`crate::review_binding`]): равны они только содержимым блоков, а это
/// функция записей `upgrade!`, и записи сравниваются сами. `None` — метки не
/// разобрать: нечитаемое состояние никому не равно.
pub(crate) fn without_blocks(text: &str) -> Option<String> {
    let marked = blocks(text).ok()?;
    Some(rebuild(text, &marked, |_| String::new()))
}

/// Версии размеченных блоков файла по порядку; `None` — метки не разобрать.
/// Ручка ослабления ([`crate::loosening`]) называет снятые блоки по версии.
pub(crate) fn versions(text: &str) -> Option<Vec<String>> {
    let marked = blocks(text).ok()?;
    Some(marked.into_iter().map(|block| block.version).collect())
}

/// `emit changelog [--check]`. Журнал не сворачивается: блоки от него не зависят.
pub(crate) fn run(check: bool) -> Result<u8, Refusal> {
    let repo = crate::git::Repo::discover(Path::new("."))
        .map_err(|problem| usage(problem.code, problem.reason))?;
    let notes = fresh(&repo.root, &repo.config).map_err(|(code, text)| refused(code, text))?;
    let Some(notes) = notes else {
        println!("{FILE}: no marked upgrade-notes block — nothing to generate");
        return Ok(0);
    };
    if !notes.stale() {
        println!("{FILE} is fresh");
        return Ok(0);
    }
    if check {
        return Err(refused(
            code::CHANGELOG_STALE,
            format!("{FILE} is stale: run cargo dacc emit changelog"),
        ));
    }
    fs::write(repo.root.join(FILE), &notes.fresh)
        .map_err(|error| refused(code::FILE_NOT_READ, format!("{FILE} not written: {error}")))?;
    println!("{FILE} written");
    crate::outcome::changed(FILE);
    Ok(0)
}

#[cfg(test)]
#[path = "changelog_emit_tests.rs"]
mod tests;
