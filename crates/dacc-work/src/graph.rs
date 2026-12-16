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

/// Правило — `LintsInherited`. Суждение о правиле другой меры не выносится: оно ложно.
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

/// Член соблюдает правило `LintsInherited`: наследует линты рабочего пространства либо его манифест
/// записан в известный долг правила с мерой 1 (долг члена — 0 или 1). Запись другого члена и
/// запись с другим числом члена не оправдывают.
#[must_use]
pub const fn lints_inherited_or_known(rule: &Rule, manifest: &str, lints: Lints) -> bool {
    if !is_lints_rule(rule) {
        return false;
    }
    match lints {
        Lints::Workspace => true,
        Lints::Own | Lints::Absent => matches!(recorded(rule, manifest), Some(1)),
    }
}

/// Запись долга члена по правилу `LintsInherited` ещё нужна: у члена нет записи либо его линты всё
/// ещё не наследуются. Запись на члена, который уже наследует линты, устарела — храповик
/// двусторонний, как у остальных мер: погашенный долг остаётся ошибкой, пока запись не снята.
#[must_use]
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
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            DepKind::Normal => "normal",
            DepKind::Build => "build",
            DepKind::Dev => "dev",
        }
    }
}

/// Ребро `from -> to` заданного вида не запрещено правилом `BannedEdges`: пара не та, которую правило
/// называет, или вид не из его перечня (пустой перечень — любой вид). Имена сравниваются целиком, а
/// не по префиксу, и ребро направленное. Суждение закрыто: правило с мерой другого вида не
/// разрешает ничего. Скан порождает утверждение на каждое ребро снимка между `from` и `to` правила;
/// запрещает ли его запись, решает эта функция.
#[must_use]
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

/// Имя есть в перечне: сравнение целиком.
const fn names_contain(list: &[&str], name: &str) -> bool {
    let mut i = 0;
    while i < list.len() {
        if slug_eq(list[i], name) {
            return true;
        }
        i += 1;
    }
    false
}

/// Член соблюдает правило `BuildScripts`: у него нет build-скрипта либо он назван в перечне `allowed`.
/// Имя сравнивается целиком. Суждение закрыто: правило с мерой другого вида не оправдывает никого.
/// Скан порождает утверждение на каждого члена снимка.
#[must_use]
pub const fn build_script_allowed(rule: &Rule, member: &str, has_build_script: bool) -> bool {
    let Measure::BuildScripts { allowed } = &rule.measure else {
        return false;
    };
    !has_build_script || names_contain(allowed, member)
}

/// Разрешение члену ещё нужно: он не назван в перечне либо у него есть build-скрипт. Названный член
/// без build-скрипта — устаревшее разрешение: храповик двусторонний, и пока оно в перечне, скрипт
/// вернулся бы без ручки. Суждение закрыто, как у `build_script_allowed`. Скан порождает утверждение
/// на каждого названного в перечне члена.
#[must_use]
pub const fn build_allowance_needed(rule: &Rule, member: &str, has_build_script: bool) -> bool {
    let Measure::BuildScripts { allowed } = &rule.measure else {
        return false;
    };
    has_build_script || !names_contain(allowed, member)
}

/// Вид входит в проверку правила: перечень пуст (все виды) или называет его.
const fn kind_counts(kinds: &[&str], kind: DepKind) -> bool {
    if kinds.is_empty() {
        return true;
    }
    let mut i = 0;
    while i < kinds.len() {
        if slug_eq(kinds[i], kind.name()) {
            return true;
        }
        i += 1;
    }
    false
}

/// Номер члена в списке; `None` — такого члена нет.
const fn index_of<const N: usize>(members: &[&str; N], name: &str) -> Option<usize> {
    let mut i = 0;
    while i < N {
        if slug_eq(members[i], name) {
            return Some(i);
        }
        i += 1;
    }
    None
}

/// Снимает входящие рёбра, выходящие из вычеркнутого члена `member`.
const fn release_edges<const N: usize, const E: usize>(
    member: usize,
    from: &[usize; E],
    to: &[usize; E],
    live: &[bool; E],
    incoming: &mut [usize; N],
) {
    let mut edge = 0;
    while edge < E {
        if live[edge] && from[edge] == member {
            incoming[to[edge]] -= 1;
        }
        edge += 1;
    }
}

/// Граф членов по рёбрам видов правила Acyclic не имеет цикла. Члены — снимок, рёбра — все его
/// зависимости `(от, к, вид)`; рёбра видов вне перечня правила (пустой перечень — все) в граф не
/// входят. Цикл ищет вычеркивание: пока есть член без входящих рёбер графа, его вычёркивают вместе с
/// его исходящими рёбрами; граф ацикличен, если вычеркнуты все члены, а оставшиеся замыкают цикл —
/// от любого начала, в том числе не достижимого из первого члена. Суждение закрыто: правило другой
/// меры и ребро с концом вне списка членов не оправдываются. Скан порождает по одному такому
/// утверждению на правило и называет в сообщении цикл, который нашёл сам.
#[must_use]
pub const fn graph_is_acyclic<const N: usize, const E: usize>(
    rule: &Rule,
    members: &[&str; N],
    edges: &[(&str, &str, DepKind); E],
) -> bool {
    let Measure::Acyclic { kinds } = &rule.measure else {
        return false;
    };
    let mut from = [0usize; E];
    let mut to = [0usize; E];
    let mut live = [false; E];
    let mut incoming = [0usize; N];
    let mut e = 0;
    while e < E {
        let (Some(start), Some(end)) =
            (index_of(members, edges[e].0), index_of(members, edges[e].1))
        else {
            return false;
        };
        from[e] = start;
        to[e] = end;
        live[e] = kind_counts(kinds, edges[e].2);
        if live[e] {
            incoming[end] += 1;
        }
        e += 1;
    }
    let mut removed = [false; N];
    let mut done = 0;
    loop {
        let mut progress = false;
        let mut member = 0;
        while member < N {
            if !removed[member] && incoming[member] == 0 {
                removed[member] = true;
                done += 1;
                progress = true;
                release_edges(member, &from, &to, &live, &mut incoming);
            }
            member += 1;
        }
        if !progress {
            return done == N;
        }
    }
}

#[cfg(test)]
#[path = "graph_tests.rs"]
mod graph_tests;
