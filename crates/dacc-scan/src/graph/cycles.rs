//! `Acyclic { kinds }` в сборке реестра (решение 68): граф членов по рёбрам зависимостей названных
//! видов (пусто — всех трёх) не имеет цикла. Скан порождает одно утверждение на правило над
//! `dacc_work::graph_is_acyclic` с членами снимка и всеми его рёбрами; какие рёбра образуют граф и
//! есть ли в нём цикл, решает компилятор по записи правила.
//!
//! Сообщение утверждения собирает скан, а форматированная паника в `const` недоступна, поэтому цикл,
//! который назовёт сообщение, ищет сам скан обходом в глубину по порядку снимка. Это подсказка для
//! человека, а не вердикт: вердикт выносит компилятор. Если скан цикла не нашёл, а компилятор нашёл,
//! сообщение говорит об этом без пути.
//!
//! Зависимость от имени, которого нет среди членов, — отказ: снимок порождается командой по
//! членам пространства, и такое имя — правка вручную или устаревший снимок; граф, о котором
//! известно не всё, зелёным не судят. У правила нет известного долга (`check_known`): цикл разрывают.

use std::fmt::Write as _;

use dacc_core::anchor_rules::slug_ident;

use crate::rules::ScannedRule;
use crate::workspace::Member;
use crate::Kind;
use crate::ScanError;

/// Ребро входит в граф правила: перечень видов пуст (все) или называет вид ребра.
fn counts(kinds: &[String], kind: Kind) -> bool {
    kinds.is_empty() || kinds.iter().any(|named| named == kind.name())
}

/// Состояние члена при обходе в глубину.
#[derive(Clone, Copy, PartialEq)]
enum Visit {
    New,
    OnPath,
    Done,
}

/// Первый цикл, найденный обходом в глубину по порядку членов и их зависимостей в снимке: имена по
/// пути `a -> b -> a`, начало и конец совпадают. `None` — цикла в графе нет. Зависимость от имени
/// вне членов обход пропускает: её отказ — забота `checks`.
pub(super) fn find_cycle(members: &[Member], kinds: &[String]) -> Option<Vec<String>> {
    let mut state = vec![Visit::New; members.len()];
    let mut path: Vec<usize> = Vec::new();
    for start in 0..members.len() {
        if state.get(start) == Some(&Visit::New) {
            if let Some(cycle) = walk(start, members, kinds, &mut state, &mut path) {
                // Индексы цикла выданы обходом по тому же снимку; выход за него — «цикла нет»,
                // как и любой другой случай, когда подсказка не нашлась.
                return cycle
                    .into_iter()
                    .map(|at| members.get(at).map(|member| member.name.clone()))
                    .collect();
            }
        }
    }
    None
}

fn walk(
    at: usize,
    members: &[Member],
    kinds: &[String],
    state: &mut [Visit],
    path: &mut Vec<usize>,
) -> Option<Vec<usize>> {
    // Индексы `at` и `next` берутся из позиций в `members`, а `state` заведён по его длине.
    *state.get_mut(at)? = Visit::OnPath;
    path.push(at);
    for dep in members
        .get(at)?
        .deps
        .iter()
        .filter(|dep| counts(kinds, dep.kind))
    {
        let Some(next) = members.iter().position(|member| member.name == dep.name) else {
            continue;
        };
        match *state.get(next)? {
            Visit::OnPath => {
                let from = path.iter().position(|&member| member == next)?;
                let mut cycle = path.get(from..)?.to_vec();
                cycle.push(next);
                return Some(cycle);
            }
            Visit::New => {
                if let Some(cycle) = walk(next, members, kinds, state, path) {
                    return Some(cycle);
                }
            }
            Visit::Done => {}
        }
    }
    path.pop();
    *state.get_mut(at)? = Visit::Done;
    None
}

/// Утверждение правила: члены снимка и все его рёбра.
pub(super) fn checks(
    rule: &ScannedRule,
    kinds: &[String],
    members: &[Member],
    snapshot: &str,
    out: &mut String,
) -> Result<(), ScanError> {
    for member in members {
        if let Some(dep) = member
            .deps
            .iter()
            .find(|dep| !members.iter().any(|other| other.name == dep.name))
        {
            return Err(ScanError::parse(
                &rule.file,
                format!(
                    "the member `{}` depends on `{}`, which is not a member of {snapshot}: the graph cannot be judged, run cargo dacc emit workspace",
                    member.name, dep.name
                ),
            ));
        }
    }
    let (ident, id) = (slug_ident(&rule.id), &rule.id);
    let judged = if kinds.is_empty() {
        "normal, build, dev".to_owned()
    } else {
        kinds.join(", ")
    };
    let message = match find_cycle(members, kinds) {
        Some(cycle) => format!(
            "dacc: the rule {id}: the member graph over the {judged} dependencies has a cycle {} — remove one of its dependencies, or narrow the kinds of the rule",
            cycle.join(" -> ")
        ),
        None => format!(
            "dacc: the rule {id}: the member graph over the {judged} dependencies is not acyclic — remove a dependency of the cycle, or narrow the kinds of the rule"
        ),
    };
    let names: Vec<String> = members
        .iter()
        .map(|member| format!("{:?}", member.name))
        .collect();
    let _ = writeln!(
        out,
        "// The member graph of the workspace snapshot has no cycle in the kinds of {id} — the compiler evaluates it."
    );
    // Обход по графу большого пространства занимает у компилятора много шагов; предел «вычисление
    // длится долго» бережёт от бесконечного цикла, а у этого цикла конец доказан.
    let _ = writeln!(out, "#[allow(long_running_const_eval)]");
    let _ = writeln!(out, "const _: () = assert!(");
    let _ = writeln!(
        out,
        "    dacc_work::graph_is_acyclic(&{ident}::RULE, &[{}], &[",
        names.join(", ")
    );
    for member in members {
        for dep in &member.deps {
            let _ = writeln!(
                out,
                "        ({:?}, {:?}, dacc_work::DepKind::{}),",
                member.name,
                dep.name,
                dep.kind.variant()
            );
        }
    }
    let _ = writeln!(out, "    ]),");
    let _ = writeln!(out, "    {message:?}");
    let _ = writeln!(out, ");");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workspace;

    /// Члены из строк `имя: зависимости`.
    fn members(lines: &[(&str, &str)]) -> Vec<Member> {
        let mut text = String::new();
        for &(name, deps) in lines {
            text.extend([
                name,
                "\tcrates/",
                name,
                "\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=",
                deps,
                "\text=\tpublish=yes\n",
            ]);
        }
        workspace::parse(&text, "workspace.tsv").expect("a valid snapshot")
    }

    fn kinds(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_owned()).collect()
    }

    #[test]
    fn an_acyclic_graph_has_no_cycle() {
        let graph = members(&[
            ("a", ""),
            ("b", "a:normal"),
            ("c", "a:dev,b:normal,b:build"),
        ]);
        assert_eq!(find_cycle(&graph, &[]), None);
        assert_eq!(find_cycle(&members(&[("a", "")]), &[]), None);
        assert_eq!(find_cycle(&[], &[]), None);
    }

    /// Путь начинается с члена, в который вернулось ребро, и им же кончается; порядок —
    /// направление зависимостей.
    #[test]
    fn the_cycle_is_named_as_a_closed_path() {
        let graph = members(&[("a", "b:normal"), ("b", "a:normal")]);
        assert_eq!(find_cycle(&graph, &[]), Some(kinds(&["a", "b", "a"])));
        let graph = members(&[("a", "c:normal"), ("b", "a:normal"), ("c", "b:build")]);
        assert_eq!(find_cycle(&graph, &[]), Some(kinds(&["a", "c", "b", "a"])));
    }

    /// Хвост до цикла в путь не входит: названо замкнутое кольцо, а не весь обход.
    #[test]
    fn the_tail_before_the_cycle_is_not_in_the_path() {
        let graph = members(&[("a", "b:normal"), ("b", "c:normal"), ("c", "b:normal")]);
        assert_eq!(find_cycle(&graph, &[]), Some(kinds(&["b", "c", "b"])));
    }

    /// Цикл вдали от первого члена найден: обход стартует с каждого ещё не посещённого.
    #[test]
    fn a_cycle_away_from_the_first_member_is_found() {
        let graph = members(&[("a", ""), ("b", "c:normal"), ("c", "b:normal")]);
        assert_eq!(find_cycle(&graph, &[]), Some(kinds(&["b", "c", "b"])));
    }

    /// Рёбра видов вне перечня в граф не входят.
    #[test]
    fn only_the_named_kinds_make_the_graph() {
        let graph = members(&[("a", "b:dev"), ("b", "a:normal")]);
        assert_eq!(find_cycle(&graph, &[]), Some(kinds(&["a", "b", "a"])));
        assert_eq!(find_cycle(&graph, &kinds(&["normal", "build"])), None);
        assert_eq!(find_cycle(&graph, &kinds(&["dev"])), None);
        assert_eq!(
            find_cycle(&graph, &kinds(&["dev", "normal"])),
            Some(kinds(&["a", "b", "a"]))
        );
    }

    /// Ромб — не цикл: член, до которого дошли двумя путями, посещён один раз.
    #[test]
    fn a_diamond_is_not_a_cycle() {
        let graph = members(&[
            ("a", "b:normal,c:normal"),
            ("b", "d:normal"),
            ("c", "d:normal"),
            ("d", ""),
        ]);
        assert_eq!(find_cycle(&graph, &[]), None);
    }
}
