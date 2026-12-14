//! Журнал по диапазону коммитов (работа w-gate-landing-recheck): проверки
//! событий журнала, которые хук pre-commit исполняет для одного создаваемого
//! коммита, шаг журнала исполняет и для диапазона `<опора>..<--at>`, коммит за
//! коммитом, и тем же способом для `push-check`. Хук можно обойти
//! (`git commit --no-verify`), поэтому те же проверки стоят там, где коммит
//! уходит в общий репозиторий.
//!
//! Одна проверка на весь диапазон от одной опоры неверна: профиль, запись
//! работы и проверка могут появиться в середине диапазона, приземление `self`
//! внесено своим коммитом, а не последним. Поэтому каждый коммит диапазона,
//! тронувший журнал, судится как в хуке: опора — его родитель, события — журнал
//! в его дереве, `self` — он сам, хэш дерева без журнала — его. Судит тот же
//! набор: хэш `self`, исполнитель, пометка начального приземления и права с
//! независимостью приземления ([`Gate::commit_checks`]).
//!
//! Без обратной силы: коммит диапазона, чей Cargo.lock закрепляет dacc-work
//! ниже `version::JOURNAL_RANGE_SINCE`, не судится (см. `journal_landing`). Это
//! относится и к приземлениям из истории (`journal_history`): их судит тот же
//! шаг диапазона, коммит за коммитом, и слияние, написавшее такое приземление,
//! отвергается.
//!
//! Слияние. Событие, которого нет ни в одном родителе слияния, написано в самом
//! слиянии и судится как приземление (права и независимость); событие, принесённое
//! родителем, судится на коммите, который его написал: тот в диапазоне же.
//!
//! Диапазон — набор коммитов, а не дерево: проверяемое дерево считается деревом
//! последнего коммита диапазона (`push-check`, `work land`), и непроверенных записей сверх
//! него шаг не ищет.

use super::journal_landing::Recheck;
use super::Gate;
use crate::{git, loosening, proof};
use dacc_journal::Event;

/// Отказы проверок событий журнала по видам: тексты и коды, в порядке отказа
/// шага журнала.
#[derive(Default)]
pub(super) struct Checks {
    /// Приземления `self` против истории (`journal_self`).
    pub(super) landed: Vec<String>,
    /// Пометка начального приземления (`journal_bootstrap`).
    pub(super) bootstraps: Vec<String>,
    /// Исполнитель без записи допуска (`journal_executor`).
    pub(super) executors: Vec<String>,
    /// Права и независимость приземления (`journal_landing`).
    pub(super) rechecks: Vec<Recheck>,
    /// Приземления из истории, записанные не так, как пишет импорт
    /// (`journal_history`).
    pub(super) histories: Vec<String>,
}

impl Checks {
    fn merge(&mut self, other: Checks) {
        self.landed.extend(other.landed);
        self.bootstraps.extend(other.bootstraps);
        self.executors.extend(other.executors);
        self.rechecks.extend(other.rechecks);
        self.histories.extend(other.histories);
    }

    /// Все отказы строками для хука: текст и код отказа.
    pub(crate) fn lines(&self) -> Vec<String> {
        let plain = self
            .landed
            .iter()
            .chain(&self.bootstraps)
            .chain(&self.executors)
            .cloned();
        let history = self
            .histories
            .iter()
            .map(|text| format!("{text} [{}]", crate::code::HISTORY_EVIDENCE));
        let coded = self
            .rechecks
            .iter()
            .map(|(code, text)| format!("{text} [{code}]"));
        plain.chain(history).chain(coded).collect()
    }
}

impl Gate {
    /// Проверки событий журнала: без диапазона — одним шагом от опоры по
    /// событиям проверяемого дерева, с диапазоном — коммит за коммитом.
    pub(super) fn journal_checks(&self, tree_events: &[Event]) -> Checks {
        if self.range.is_empty() {
            return self.commit_checks(tree_events);
        }
        let mut all = Checks::default();
        for commit in self.range_commits() {
            all.merge(self.range_step(&commit));
        }
        all
    }

    /// Проверки событий одного коммита, действительные для хука, диапазона и
    /// приземления: опора, хэш дерева и коммит заданы видом калитки.
    pub(super) fn commit_checks(&self, events: &[Event]) -> Checks {
        Checks {
            landed: self.self_landed_problems(events),
            bootstraps: self.bootstrap_problems(events),
            executors: self.executor_problems(events),
            rechecks: self.landing_recheck(events),
            histories: self.history_problems(events, |_| true),
        }
    }

    /// Коммиты диапазона, трогавшие журнал, от старого к новому. Без упрощения
    /// истории по путям: слияние, написавшее запись, не теряется.
    fn range_commits(&self) -> Vec<String> {
        let (file, dir) = (self.config.journal_file(), self.config.journal_dir());
        let mut args = vec!["rev-list", "--reverse", "--topo-order", "--full-history"];
        args.extend(self.range.iter().map(String::as_str));
        args.extend(["--", &file, &dir]);
        git::read(&self.root, &args)
            .map(|out| out.lines().map(str::to_owned).collect())
            .unwrap_or_default()
    }

    /// Судит один коммит диапазона. Коммит, чей Cargo.lock закрепляет dacc-work
    /// ниже версии правила, сделан до него и им не судится (без обратной силы,
    /// как в `msg-check --range`): первая отправка после выпуска правила не
    /// наказывает прошлые приземления. Создаваемый коммит хука pre-commit в
    /// диапазон не входит и судится всегда.
    fn range_step(&self, commit: &str) -> Checks {
        if crate::version::commit_pins_tool_below(
            &self.root,
            commit,
            crate::version::JOURNAL_RANGE_SINCE,
        ) {
            return Checks::default();
        }
        let parents = self.parents_of(commit);
        let mut view = self.clone();
        view.range = Vec::new();
        view.step = Some(commit.to_owned());
        view.base = format!("{commit}^");
        let events = loosening::journal_events(&self.root, commit, &self.config);
        if parents.len() < 2 {
            view.content_hash = proof::content_hash(&self.root, &self.config.journal_dir(), commit);
            return view.commit_checks(&events);
        }
        // Слияние: событие, которого нет ни в одном родителе, написано в нём.
        let inherited: Vec<Event> = parents
            .iter()
            .flat_map(|parent| loosening::journal_events(&self.root, parent, &self.config))
            .collect();
        let written = |event: &Event| !inherited.iter().any(|old| same_event(old, event));
        Checks {
            rechecks: view.landing_recheck_where(&events, written),
            histories: view.history_problems(&events, written),
            ..Checks::default()
        }
    }

    /// Родители коммита.
    pub(super) fn parents_of(&self, commit: &str) -> Vec<String> {
        git::read(&self.root, &["rev-list", "--parents", "-n", "1", commit])
            .map(|line| line.split_whitespace().skip(1).map(str::to_owned).collect())
            .unwrap_or_default()
    }
}

/// То же событие по содержанию, без места записи в журнале.
pub(super) fn same_event(left: &Event, right: &Event) -> bool {
    left.subject == right.subject
        && left.at == right.at
        && left.kind == right.kind
        && left.bootstrap == right.bootstrap
}
