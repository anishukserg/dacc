//! Шаг 3 калитки: журнал. Дописывание журнала сверяется с опорой — HEAD
//! или ревизией `--base`: `work land --commit` приземляет и коммит, после
//! которого журнал уже дописан, сверяя его с родителем этого коммита (работа
//! w-land-older-commit). Приземление `self` — в одном коммите с содержанием —
//! сверяется в `journal_self` (ADR-2026-063). Права и независимость новых
//! приземлений перепроверяет `journal_landing` (w-gate-landing-recheck), а новые
//! восстановленные из истории судит `journal_history` (w-history-evidence).

use super::{fail, start_fail, Fail, Gate};
use crate::{code, git, proof};
use dacc_journal::Kind;
use std::fs;
use std::path::{Path, PathBuf};

impl Gate {
    /// Шаг 3: файлы событий из опоры (HEAD или `--base`) не изменены и не удалены, а каждое
    /// приземление ссылается на существующий коммит, дерево которого без
    /// журнала совпадает с деревом события. Каждое новое приземление проходит
    /// права и независимость команды (`journal_landing`). Законность переходов
    /// проверяет сборка крейта документов.
    pub(super) fn journal(&mut self) -> Result<(), Fail> {
        let dir = self.tree.join(self.config.journal_dir());
        let file = self.tree.join(self.config.journal_file());
        if !dir.is_dir() && !file.is_file() {
            self.skipped.push("journal");
            return Ok(());
        }
        let mut problems = self.changed_event_files();
        problems.extend(self.changed_journal_file());
        // Одна запись и прежний каталог читаются вместе (решение 43).
        let (file_events, _) = dacc_journal::read_file(&file)
            .map_err(|error| start_fail(format!("journal not read: {error}")))?;
        let (dir_events, _) = if dir.is_dir() {
            dacc_journal::read_dir(&dir)
                .map_err(|error| start_fail(format!("journal not read: {error}")))?
        } else {
            (Vec::new(), Vec::new())
        };
        let mut events = file_events;
        events.extend(dir_events);
        for event in &events {
            let Kind::Landed { commit, tree, .. } = &event.kind else {
                continue;
            };
            // Приземление `self` сверяется с внёсшим его коммитом отдельно.
            if event.kind.is_self_landed() {
                continue;
            }
            let object = format!("{commit}^{{commit}}");
            if !git::succeeds(&self.root, &["cat-file", "-e", &object]) {
                problems.push(format!(
                    "{}: commit {commit} is not in the repository",
                    event.file
                ));
            } else if proof::content_hash(&self.root, &self.config.journal_dir(), commit).as_deref()
                != Some(tree.as_str())
            {
                problems.push(format!(
                    "{}: the tree of commit {commit} without the journal differs from the event tree",
                    event.file
                ));
            }
        }
        let checks = self.journal_checks(&events);
        problems.extend(checks.landed);
        let (executors, bootstraps) = (checks.executors, checks.bootstraps);
        let histories = checks.histories;
        for problem in problems
            .iter()
            .chain(&executors)
            .chain(&bootstraps)
            .chain(&histories)
        {
            println!("  journal: {problem}");
        }
        if !problems.is_empty() {
            return Err(fail("journal differs from history (decision 15)"));
        }
        if !bootstraps.is_empty() {
            // Пометка начального приземления без оснований (w-admission-bootstrap).
            return Err(Fail {
                step: "journal marks a bootstrap landing that the history does not justify"
                    .to_owned(),
                refusal: code::BOOTSTRAP_UNJUSTIFIED,
                exit_code: 1,
            });
        }
        if !executors.is_empty() {
            // Одна причина — свой код и исправление (w-landing-executor).
            return Err(Fail {
                step: "journal names an executor with no admission record".to_owned(),
                refusal: code::JOURNAL_EXECUTOR,
                exit_code: 1,
            });
        }
        if !histories.is_empty() {
            // Восстановление из истории не так, как пишет импорт: свой код и
            // исправление (w-history-evidence). Права такому событию решать не из
            // чего, поэтому отказ идёт раньше перепроверки прав.
            return Err(Fail {
                step: "journal restores a landing from history that the history does not justify"
                    .to_owned(),
                refusal: code::HISTORY_EVIDENCE,
                exit_code: 1,
            });
        }
        // Права и независимость новых приземлений — теми же функциями, что у
        // `work land` (w-gate-landing-recheck); идут после проверки имён: у
        // события без известного исполнителя право решать не из чего.
        let rechecks = checks.rechecks;
        for (_, text) in &rechecks {
            println!("  journal: {text}");
        }
        if let Some((refusal, text)) = rechecks.into_iter().next() {
            return Err(Fail {
                step: format!("{}: {text}", crate::land_rights::RECHECK_STEP),
                refusal,
                exit_code: 1,
            });
        }
        self.passed += 1;
        Ok(())
    }

    /// Файлы событий из опоры, изменённые или удалённые в дереве. Без опоры —
    /// первый коммит — сравнивать не с чем.
    fn changed_event_files(&self) -> Vec<String> {
        let journal = self.config.journal_dir();
        let Some(listing) = git::read(
            &self.root,
            &["ls-tree", "-r", "-z", &self.base, "--", &journal],
        ) else {
            return Vec::new();
        };
        let mut problems = Vec::new();
        let mut present = Vec::new();
        for entry in listing.split('\0') {
            let Some((meta, path)) = entry.split_once('\t') else {
                continue;
            };
            let Some(sha) = meta.split_whitespace().nth(2) else {
                continue;
            };
            if Path::new(path).extension().is_none_or(|ext| ext != "toml") {
                continue;
            }
            let file = self.tree.join(path);
            if file.is_file() {
                present.push((sha.to_owned(), path.to_owned(), file));
            } else {
                problems.push(format!("{path}: event file deleted"));
            }
        }
        let files: Vec<PathBuf> = present.iter().map(|(_, _, file)| file.clone()).collect();
        let hashes = proof::file_hashes(&self.root, &files);
        for ((sha, path, _), hash) in present.iter().zip(hashes) {
            if hash.as_deref() != Some(sha.as_str()) {
                problems.push(format!("{path}: event file changed"));
            }
        }
        problems
    }

    /// Одна запись журнала из опоры (решение 43): прежняя версия — префикс новой,
    /// поэтому событие не переписывается, а только дописывается. Нет файла в
    /// опоре — первый коммит — сравнивать не с чем.
    fn changed_journal_file(&self) -> Vec<String> {
        let journal = self.config.journal_file();
        let Some(head) = git::read(&self.root, &["show", &format!("{}:{journal}", self.base)])
        else {
            return Vec::new();
        };
        let text = fs::read_to_string(self.tree.join(&journal)).unwrap_or_default();
        if !text.starts_with(&head) {
            return vec![format!(
                "{journal}: the journal file is not append-only (the committed version is not a prefix)"
            )];
        }
        Vec::new()
    }
}
