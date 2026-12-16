//! Аргументы калитки. `--build <суффикс>` задаёт основной каталог сборки
//! `target/gate-<суффикс>` вместо выбранного по дереву (`target/gate-tree` у
//! рабочего дерева, `target/gate` у остальных): у каждого дерева свой каталог, и
//! свежесть единиц сборки не решается временами изменения файлов двух разных
//! деревьев (работы w-gate-target-isolation и w-gate-tree-isolation).

use super::{start_fail, Fail};
use crate::format;
use std::ffi::OsString;
use std::path::PathBuf;

pub(super) struct Args {
    pub(super) repo: Option<PathBuf>,
    pub(super) tree: Option<PathBuf>,
    pub(super) base: Option<String>,
    /// Коммит, чья дата коммитера судит сроки заявок; без него — опора.
    pub(super) at: Option<String>,
    /// Суффикс основного каталога сборки; без него — `target/gate-tree` у
    /// рабочего дерева и `target/gate` у выгруженного.
    pub(super) build: Option<String>,
    pub(super) journal_only: bool,
    pub(super) full: bool,
    /// `--nightly`: ночной прогон — только ночные добавочные шаги проекта
    /// (ADR-2026-082), без шагов остальных ярусов.
    pub(super) nightly: bool,
    /// `--records-tier`: просьба хука pre-commit о ярусе записей (ADR-2026-077).
    pub(super) records_tier: bool,
    /// `--commit-tier`: ярус записей выключен, ярус коммита идёт как есть.
    pub(super) commit_tier: bool,
    /// Хэш дерева без журнала проверяемого дерева: им сверяются приземления
    /// `self`, внесённые этим деревом (ADR-2026-063).
    pub(super) content_hash: Option<String>,
}

impl Args {
    pub(super) fn parse(args: &[OsString]) -> Result<Args, Fail> {
        let mut parsed = Args {
            repo: None,
            tree: None,
            base: None,
            at: None,
            build: None,
            journal_only: false,
            full: false,
            nightly: false,
            records_tier: false,
            commit_tier: false,
            content_hash: None,
        };
        let mut rest = args;
        while let Some((first, tail)) = rest.split_first() {
            match first.to_str() {
                Some("--repo") => {
                    let (dir, tail) = tail
                        .split_first()
                        .ok_or_else(|| start_fail("--repo needs a directory"))?;
                    parsed.repo = Some(PathBuf::from(dir));
                    rest = tail;
                }
                Some("--base") => {
                    let (rev, tail) = tail
                        .split_first()
                        .ok_or_else(|| start_fail("--base needs a revision"))?;
                    parsed.base = Some(rev.to_string_lossy().into_owned());
                    rest = tail;
                }
                Some("--at") => {
                    let (rev, tail) = tail
                        .split_first()
                        .ok_or_else(|| start_fail("--at needs a revision"))?;
                    parsed.at = Some(rev.to_string_lossy().into_owned());
                    rest = tail;
                }
                Some("--build") => {
                    let (suffix, tail) = tail
                        .split_first()
                        .ok_or_else(|| start_fail("--build needs a build directory suffix"))?;
                    parsed.build = Some(build_suffix(suffix)?);
                    rest = tail;
                }
                Some("--content-hash") => {
                    let (hash, tail) = tail
                        .split_first()
                        .ok_or_else(|| start_fail("--content-hash needs a tree hash"))?;
                    parsed.content_hash = Some(hash.to_string_lossy().into_owned());
                    rest = tail;
                }
                Some("--journal-only") => {
                    parsed.journal_only = true;
                    rest = tail;
                }
                Some("--full") => {
                    parsed.full = true;
                    rest = tail;
                }
                Some("--nightly") => {
                    parsed.nightly = true;
                    rest = tail;
                }
                Some("--records-tier") => {
                    parsed.records_tier = true;
                    rest = tail;
                }
                Some("--commit-tier") => {
                    parsed.commit_tier = true;
                    rest = tail;
                }
                Some("--format") => {
                    let (value, tail) = tail
                        .split_first()
                        .ok_or_else(|| start_fail("--format needs `json` or `text`"))?;
                    let value = value
                        .to_str()
                        .ok_or_else(|| start_fail("--format value is not UTF-8"))?;
                    format::parse(value).map_err(start_fail)?;
                    rest = tail;
                }
                _ if parsed.tree.is_none() => {
                    parsed.tree = Some(PathBuf::from(first));
                    rest = tail;
                }
                _ => {
                    return Err(start_fail(format!(
                        "extra argument {}",
                        first.to_string_lossy()
                    )))
                }
            }
        }
        parsed.check_tiers()?;
        Ok(parsed)
    }

    /// Ночной прогон — отдельный ярус, а не надбавка к другому: сочетание с
    /// флагом яруса не имеет смысла, и молчаливый выбор одного из них скрыл бы,
    /// какой ярус прошёл.
    fn check_tiers(&self) -> Result<(), Fail> {
        if self.nightly && (self.full || self.journal_only || self.records_tier || self.commit_tier)
        {
            return Err(start_fail(
                "--nightly runs the nightly steps only and takes no tier flag (--full, --records-tier, --commit-tier, --journal-only)",
            ));
        }
        Ok(())
    }

    /// Ярус записей просят и он разрешён: просьбы `--records-tier` мало, если
    /// названы `--commit-tier`, `--full` или `--journal-only` — сомнение решается
    /// в сторону длинного яруса (ADR-2026-077): запрет главнее просьбы, а
    /// приземление идёт полным ярусом.
    pub(super) fn records(&self) -> bool {
        self.records_tier && !self.commit_tier && !self.full && !self.journal_only
    }
}

/// Суффикс каталога сборки: буквы, цифры и дефис, чтобы значение не вывело
/// каталог из `target/`.
fn build_suffix(value: &OsString) -> Result<String, Fail> {
    let text = value
        .to_str()
        .filter(|text| {
            !text.is_empty()
                && text
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || ch == '-')
        })
        .ok_or_else(|| start_fail("--build takes letters, digits and `-` only"))?;
    Ok(text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(words: &[&str]) -> Args {
        let words: Vec<OsString> = words.iter().map(OsString::from).collect();
        Args::parse(&words).unwrap_or_else(|_| panic!("аргументы {words:?} разобраны"))
    }

    #[test]
    fn the_records_tier_needs_a_request_and_no_longer_tier_named() {
        assert!(parse(&["--records-tier"]).records());
        assert!(!parse(&[]).records());
        assert!(!parse(&["--commit-tier"]).records());
        // Запрет и более длинные ярусы главнее просьбы, в любом порядке.
        assert!(!parse(&["--records-tier", "--commit-tier"]).records());
        assert!(!parse(&["--commit-tier", "--records-tier"]).records());
        assert!(!parse(&["--records-tier", "--full"]).records());
        assert!(!parse(&["--records-tier", "--journal-only"]).records());
    }

    #[test]
    fn the_nightly_run_takes_no_other_tier() {
        assert!(parse(&["--nightly"]).nightly);
        assert!(!parse(&[]).nightly);
        for other in [
            "--full",
            "--records-tier",
            "--commit-tier",
            "--journal-only",
        ] {
            let words: Vec<OsString> = ["--nightly", other].iter().map(OsString::from).collect();
            assert!(Args::parse(&words).is_err(), "{other}");
        }
    }
}
