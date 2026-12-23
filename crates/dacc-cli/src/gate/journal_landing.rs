//! Перепроверка новых приземлений в журнале (работа w-gate-landing-recheck,
//! v-land-independence, третья находка): право landing, право loosen и
//! независимость проверки по радиусу судит не только `work land`/`work done`,
//! но и этот шаг калитки. Событие landed, дописанное в журнал руками и
//! закоммиченное мимо команд, проходит ровно те же проверки теми же функциями
//! и на тех же деревьях: [`crate::land_rights::check_as`] (права из дерева
//! родителя приземляемого коммита, начальное приземление, право loosen и
//! подпись), [`crate::land_independence::check`] (проверка в дереве родителя,
//! радиус — строжайший из родителя и коммита, автор — исполнитель события
//! started) и [`crate::land_rights::commit_belongs`] (коммит в истории и несёт
//! трейлер своей работы: иначе приземление называло бы любой коммит, где
//! требуемой проверки нет). Отказ несёт прежний код команды, а в тексте шага
//! названы журнал и запись, где калитка его нашла.
//!
//! Граница истории. Привязку ревью к дереву (`review-stale`, `review-not-durable`) для
//! приземления, внесённого в журнал коммитом диапазона не младше границы
//! `review_binding_through`, пересмотр не судит, если граница в силе: её ослабляющий коммит
//! приземлён держателем loosen (ADR-2026-080, [`super::journal_through`]). Остальное судится,
//! а событие хука и команд границы не читает: оно новее любой границы.
//!
//! Исполнитель — поле события, а не профиль процесса: права решаются для него.
//! Настройка (`doc`, `loosen_requires_signature`) — из опоры: это принятое
//! состояние, его не меняет коммит, которому приземление и нужно. Приземление
//! `commit = "self"` судится по коммиту, который создаётся: висячему коммиту
//! проверяемого дерева поверх опоры, как `work done` судит свой кандидат.
//! Подписать такой коммит нельзя, поэтому ослабление при
//! `loosen_requires_signature` через `self` не приземляется — как и в `work done`.
//!
//! Что не судится. Событие считается новым, как в проверке исполнителя
//! (`journal_executor`): запись `journal.toml` с номером, которого в опоре нет;
//! файл прежнего каталога журнала, которого в опоре нет, тоже новый — иначе
//! приземление можно было бы положить новым файлом мимо номера записи. Прежние
//! события, уже лежащие в опоре, не судятся: прошлое принято.
//!
//! Восстановление из истории. Приземление с `evidence = "history"` прав и
//! независимости не проверяет: оно восстанавливает работу, сделанную до журнала,
//! и таких проверок не несёт. Пропустить его вслепую нельзя: событие с этой
//! пометкой, дописанное руками для работы, сделанной уже при журнале, обошло бы
//! всё (четвёртая находка v-gate-landing-recheck, работа w-history-evidence).
//! Поэтому новое такое событие судит `journal_history`, а не этот шаг: калитка
//! принимает его лишь в виде, в каком его пишет `cargo dacc journal import`, —
//! коммитом одного журнала, для работы без других событий, на коммит из истории,
//! который старше журнала и не принадлежит другой работе, — и отказывает кодом
//! `history-evidence-invalid`.
//!
//! Граница этого суда, а не его гарантия: калитка не аттестует подтверждение
//! человека. Запись коммитом одного журнала, дописанная руками для работы без
//! событий, все коммиты которой старше журнала, неотличима от записи импорта и
//! проходит; закрыто восстановление того, что сделано при журнале, начато или
//! приземлено вместе с содержанием. Коммит без трейлера (история до трейлеров)
//! принимается по одному слову человека: чья это работа, калитке сказать нечем.
//! Старше журнала считается коммит, который лежит в истории строго раньше первого
//! коммита с событиями; приземление коммитом на ветви, влитой после начала
//! журнала, под это не подпадает, пусть ветвь и отведена до него.
//!
//! Где перепроверка держится. Три пути исполняют одни и те же проверки:
//!
//! - pre-commit: события создаваемого коммита, `self` — по висячему коммиту его
//!   дерева, остальные — по коммиту события;
//! - `push-check` до push: коммиты, которые уходят (`gate::recheck_range`, диапазон от
//!   удалённой вершины или все коммиты, которых нет в удалённых ветках);
//! - `gate --journal-only --base <начало> --at <конец>` по любому диапазону
//!   (`journal_range`), коммит за коммитом, от родителя каждого: так `push-check`
//!   судит диапазон отправки.
//!
//! Что остаётся снаружи. Локальный коммит с `--no-verify` не судится, пока не
//! дойдёт до `push-check`; `git push --no-verify` обходит и его, и тогда приземление
//! не судит никто: серверной проверки нет (решение 83, ограничение
//! l-no-server-check). Приземление в слиянии
//! судится, только если оно написано в самом слиянии; приземление, принесённое
//! слиянием, судится на коммите, который его написал, и если тот вне диапазона,
//! история принесённой ветки принимается на веру. То же с `MERGE_HEAD` в
//! pre-commit: вершина идущего слияния считается историей. Идентичности
//! объявлены, а не аттестованы: исполнитель события — слово того, кто его
//! написал.
//!
//! Обратная сила. Правило новое, и приземления, сделанные до него, им не
//! судятся: коммит диапазона (`push-check`, `--at`) пропускается, если его
//! Cargo.lock закрепляет dacc-work ниже `version::JOURNAL_RANGE_SINCE`, версии
//! ввода этого правила, 1.0.0; `msg-check --range` и правило ослабления
//! храповика судят так же, каждое по своей версии ввода. Коммит без Cargo.lock
//! или записи dacc-work судится. Пока проект не поднял закрепление до версии
//! правила, перепроверка по диапазону его коммитов не охватывает. Создаваемый
//! коммит хука pre-commit в диапазон не входит и судится всегда, как в проверке
//! ослабления.

use super::Gate;
use crate::code::{self, Code};
use crate::config::Config;
use crate::git::{self, Repo};
use crate::land_independence::{self, Author, Binding};
use crate::land_rights;
use crate::loosening::Judgement;
use dacc_journal::{entry_number, Event, Evidence, Journal, Kind, SELF_COMMIT};
use std::collections::HashSet;
use std::path::Path;
use std::process::Stdio;

/// Отказ перепроверки: код команды и текст с записью журнала.
pub(super) type Recheck = (Code, String);

impl Gate {
    /// Отказы новых приземлений проверяемого дерева; пусто — все приняты.
    pub(super) fn landing_recheck(&self, events: &[Event]) -> Vec<Recheck> {
        self.landing_recheck_where(events, |_| true)
    }

    /// То же для приземлений, которые выбирает `keep`: слияние судит только
    /// написанные в нём. Журнал для автора сворачивается из всех `events`.
    pub(super) fn landing_recheck_where(
        &self,
        events: &[Event],
        keep: impl Fn(&Event) -> bool,
    ) -> Vec<Recheck> {
        let fresh = self.fresh_landings(events, Evidence::Gate, keep);
        if fresh.is_empty() {
            return Vec::new();
        }
        let (journal, _) = dacc_journal::fold(events, &[], &[]);
        let repo = match self.recheck_repo() {
            Ok(repo) => repo,
            Err(why) => return vec![(code::TREE_NOT_READ, why)],
        };
        let tips = self.history_tips();
        let tips: Vec<&str> = tips.iter().map(String::as_str).collect();
        let mut made: Option<Result<String, String>> = None;
        let mut problems = Vec::new();
        for event in fresh {
            if let Err((code, text)) = self.recheck_one(&repo, event, &journal, &tips, &mut made) {
                problems.push((code, format!("{}: {text}", event.file)));
            }
        }
        problems
    }

    /// Новые приземления с доказательством `wanted` среди `events`, которые
    /// выбирает `keep`. Событие новое, если записи `journal.toml` с его номером
    /// в опоре нет, а файла прежнего каталога — по пути. Одно понятие нового для
    /// перепроверки приземлений и для суда над восстановленными из истории
    /// (`journal_history`).
    pub(super) fn fresh_landings<'a>(
        &self,
        events: &'a [Event],
        wanted: Evidence,
        keep: impl Fn(&Event) -> bool,
    ) -> Vec<&'a Event> {
        let landed: Vec<&Event> = events
            .iter()
            .filter(
                |event| matches!(&event.kind, Kind::Landed { evidence, .. } if *evidence == wanted),
            )
            .filter(|event| keep(event))
            .collect();
        let known = self.base_entries();
        // Файлы прежнего каталога в опоре читаются одним вызовом, и только если
        // в журнале есть приземление такого файла.
        let legacy = landed
            .iter()
            .any(|event| entry_number(&event.file).is_none())
            .then(|| self.base_legacy_files());
        landed
            .into_iter()
            .filter(|event| match entry_number(&event.file) {
                Some(number) => number >= known,
                None => legacy
                    .as_ref()
                    .is_none_or(|files| !files.contains(&event.file)),
            })
            .collect()
    }

    /// Файлы событий прежнего каталога журнала в опоре — пути от каталога
    /// журнала; опоры нет — пусто, и каждый файл новый.
    fn base_legacy_files(&self) -> HashSet<String> {
        let dir = self.config.journal_dir();
        let listing = git::read(
            &self.root,
            &["ls-tree", "-r", "--name-only", &self.base, "--", &dir],
        )
        .unwrap_or_default();
        listing
            .lines()
            .filter_map(|path| path.strip_prefix(&format!("{dir}/")))
            .map(str::to_owned)
            .collect()
    }

    /// Репозиторий проверок команды с настройкой из опоры; опоры нет — первый
    /// коммит — настройка проверяемого дерева.
    fn recheck_repo(&self) -> Result<Repo, String> {
        let config = if self.base_commit().is_some() {
            Config::read_tree(&self.root, &self.base).map_err(|error| {
                format!(
                    "the settings of the base {} are not read: {error}",
                    self.base
                )
            })?
        } else {
            self.config.clone()
        };
        Ok(Repo {
            root: self.root.clone(),
            git_dir: self.git_dir.clone(),
            common_dir: self.common_dir.clone(),
            config,
        })
    }

    /// Хэш коммита опоры; `None` — опоры нет.
    pub(super) fn base_commit(&self) -> Option<String> {
        git::read(
            &self.root,
            &[
                "rev-parse",
                "--verify",
                "-q",
                &format!("{}^{{commit}}", self.base),
            ],
        )
    }

    /// Вершины, в истории которых лежит приземляемый коммит: HEAD и, пока идёт
    /// слияние, приносимая им вершина (её приземления попадают в журнал слиянием).
    fn history_tips(&self) -> Vec<String> {
        if let Some(step) = &self.step {
            return vec![step.clone()];
        }
        let mut tips = vec!["HEAD".to_owned()];
        if git::succeeds(&self.root, &["rev-parse", "-q", "--verify", "MERGE_HEAD"]) {
            tips.push("MERGE_HEAD".to_owned());
        }
        tips
    }

    /// Проверка одного приземления теми же функциями, что у команды.
    fn recheck_one(
        &self,
        repo: &Repo,
        event: &Event,
        journal: &Journal,
        tips: &[&str],
        made: &mut Option<Result<String, String>>,
    ) -> Result<(), Recheck> {
        let Kind::Landed {
            commit, executor, ..
        } = &event.kind
        else {
            return Ok(());
        };
        let id = event.subject.id();
        let commit = if commit == SELF_COMMIT {
            match &self.step {
                // Коммит диапазона написал событие сам: он существует.
                Some(step) => {
                    land_rights::commit_belongs(&self.root, id, step, tips)
                        .map_err(|failed| refusal(&failed))?;
                    step.clone()
                }
                None => match made.get_or_insert_with(|| self.made_commit()) {
                    Ok(sha) => sha.clone(),
                    Err(why) => return Err((code::TREE_NOT_READ, why.clone())),
                },
            }
        } else if git::succeeds(
            &self.root,
            &["cat-file", "-e", &format!("{commit}^{{commit}}")],
        ) {
            land_rights::commit_belongs(&self.root, id, commit, tips)
                .map_err(|failed| refusal(&failed))?;
            commit.clone()
        } else {
            // Коммита нет в репозитории: об этом говорит сверка с историей.
            return Ok(());
        };
        let landing =
            land_rights::check_as(repo, id, &commit, executor.as_deref(), Judgement::History)
                .map_err(|failed| refusal(&failed))?;
        let author = Author::of(journal, id, journal.stage(id));
        let check = |binding| {
            land_independence::check_with(repo, id, &commit, &landing.executor, &author, binding)
        };
        let Err(refused) = check(Binding::Judged) else {
            return Ok(());
        };
        if ![code::REVIEW_STALE, code::REVIEW_NOT_DURABLE].contains(&refused.code()) {
            return Err(refusal(&refused));
        }
        // Граница истории (ADR-2026-080) прощает только привязку к дереву.
        match self.bound_by_history(repo) {
            Ok(true) => check(Binding::Excused).map_err(|failed| refusal(&failed)),
            Ok(false) => Err(refusal(&refused)),
            Err(why) => {
                let (code, text) = refusal(&refused);
                Err((code, format!("{text}; {why}")))
            }
        }
    }

    /// Висячий коммит проверяемого дерева поверх опоры — коммит, который
    /// создаётся: дерево собирается из каталога проверки во временном индексе,
    /// ссылки не двигаются. Каталог сборки калитки в дерево не входит.
    pub(super) fn made_commit(&self) -> Result<String, String> {
        let index = self
            .common_dir
            .join(format!("dacc-recheck-index-{}", std::process::id()));
        let _ = std::fs::remove_file(&index);
        let parent = self.base_commit();
        let run = |dir: &Path, args: &[&str]| -> Option<String> {
            let output = git::command(dir)
                .env("GIT_DIR", &self.git_dir)
                .env("GIT_WORK_TREE", &self.tree)
                .env("GIT_INDEX_FILE", &index)
                .env("GIT_AUTHOR_NAME", "dacc")
                .env("GIT_AUTHOR_EMAIL", "dacc@localhost")
                .env("GIT_COMMITTER_NAME", "dacc")
                .env("GIT_COMMITTER_EMAIL", "dacc@localhost")
                .args(args)
                .stderr(Stdio::null())
                .output()
                .ok()
                .filter(|out| out.status.success())?;
            Some(String::from_utf8_lossy(&output.stdout).trim().to_owned())
        };
        let built = (|| {
            if let Some(parent) = &parent {
                run(&self.tree, &["read-tree", parent])?;
            }
            let skip = format!(
                ":(top,exclude){}",
                crate::layout::GATE_TARGET
                    .split('/')
                    .next()
                    .unwrap_or("target")
            );
            run(&self.tree, &["add", "-A", "--", ".", &skip])?;
            let tree = run(&self.tree, &["write-tree"])?;
            let mut args = vec!["commit-tree", tree.as_str(), "-m", "dacc journal recheck"];
            if let Some(parent) = &parent {
                args.extend(["-p", parent.as_str()]);
            }
            run(&self.tree, &args)
        })();
        let _ = std::fs::remove_file(&index);
        built.ok_or_else(|| {
            "the commit being made cannot be built from the checked tree to recheck its landing"
                .to_owned()
        })
    }
}

/// Отказ команды как отказ перепроверки.
fn refusal(refusal: &crate::work::Refusal) -> Recheck {
    (refusal.code(), refusal.reason().to_owned())
}
