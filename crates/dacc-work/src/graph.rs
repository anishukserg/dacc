//! Факты графа рабочего пространства и суждения о них (решение 68, срез s-workspace-graph).
//!
//! Граф судится при компиляции реестра по снимку `workspace.tsv`: скан читает снимок и порождает
//! `const _: () = assert!(…)` на каждого члена над функциями этого модуля, а вычисляет их
//! компилятор — тем же способом, что `rule_discharges_live` для исполнителей долга. Факты о члене
//! — аргументы утверждения (скан их не судит), правило — его запись `RULE`: записанный долг и мера
//! читаются из неё, поэтому правка записи меняет вердикт без правки порождённого кода.
//!
//! Сообщение утверждения называет члена и правило: строка литерала собирается сканом, а
//! форматированная паника в `const` недоступна. Суждения закрыты: правило с мерой другого вида не
//! оправдывает никого.

use crate::schema::slug_eq;
use crate::Rule;
use dacc_rules::Measure;

/// Откуда у члена линты: поле `lints=` снимка рабочего пространства.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lints {
    /// `[lints] workspace = true`: линты взяты из таблицы рабочего пространства.
    Workspace,
    /// Своя таблица `[lints.*]`: линты члена пишутся в его манифесте.
    Own,
    /// Таблицы линтов нет совсем (`lints=none`).
    Absent,
}

/// Правило — LintsInherited. Суждение о правиле другой меры не выносится: оно ложно.
const fn is_lints_rule(rule: &Rule) -> bool {
    matches!(rule.measure, Measure::LintsInherited)
}

/// Записанная мера долга по манифесту `manifest`; `None` — записи нет.
const fn recorded(rule: &Rule, manifest: &str) -> Option<usize> {
    let mut i = 0;
    while i < rule.known.len() {
        if slug_eq(rule.known[i].path, manifest) {
            return Some(rule.known[i].measure);
        }
        i += 1;
    }
    None
}

/// Член соблюдает правило LintsInherited: наследует линты рабочего пространства либо его манифест
/// записан в известный долг правила с мерой 1 (долг члена — 0 или 1). Запись другого члена и
/// запись с другим числом члена не оправдывают.
pub const fn lints_inherited_or_known(rule: &Rule, manifest: &str, lints: Lints) -> bool {
    if !is_lints_rule(rule) {
        return false;
    }
    match lints {
        Lints::Workspace => true,
        Lints::Own | Lints::Absent => matches!(recorded(rule, manifest), Some(1)),
    }
}

/// Запись долга члена по правилу LintsInherited ещё нужна: у члена нет записи либо его линты всё
/// ещё не наследуются. Запись на члена, который уже наследует линты, устарела — храповик
/// двусторонний, как у остальных мер: погашенный долг остаётся ошибкой, пока запись не снята.
pub const fn lints_known_still_needed(rule: &Rule, manifest: &str, lints: Lints) -> bool {
    if !is_lints_rule(rule) {
        return false;
    }
    !(matches!(lints, Lints::Workspace) && recorded(rule, manifest).is_some())
}

/// Вид зависимости ребра снимка: `normal`, `build` или `dev`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DepKind {
    /// `[dependencies]`.
    Normal,
    /// `[build-dependencies]`.
    Build,
    /// `[dev-dependencies]`.
    Dev,
}

impl DepKind {
    /// Имя вида в снимке и в параметре `kinds` меры.
    pub const fn name(self) -> &'static str {
        match self {
            DepKind::Normal => "normal",
            DepKind::Build => "build",
            DepKind::Dev => "dev",
        }
    }
}

/// Ребро `from -> to` заданного вида не запрещено правилом BannedEdges: пара не та, которую правило
/// называет, или вид не из его перечня (пустой перечень — любой вид). Имена сравниваются целиком, а
/// не по префиксу, и ребро направленное. Суждение закрыто: правило с мерой другого вида не
/// разрешает ничего. Скан порождает утверждение на каждое ребро снимка между `from` и `to` правила;
/// запрещает ли его запись, решает эта функция.
pub const fn edge_not_banned(rule: &Rule, from: &str, to: &str, kind: DepKind) -> bool {
    let Measure::BannedEdges {
        from: banned_from,
        to: banned_to,
        kinds,
        ..
    } = &rule.measure
    else {
        return false;
    };
    if !(slug_eq(from, banned_from) && slug_eq(to, banned_to)) {
        return true;
    }
    if kinds.is_empty() {
        return false;
    }
    let mut i = 0;
    while i < kinds.len() {
        if slug_eq(kinds[i], kind.name()) {
            return false;
        }
        i += 1;
    }
    true
}

#[cfg(test)]
#[path = "graph_tests.rs"]
mod graph_tests;
