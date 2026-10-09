//! Запись правила о форме дерева (решения 56 и 60, срез s-rules-entry).
//!
//! Правило — мера и список известного долга: путь, записанная мера и работа,
//! которая долг погасит. Записи нужны скану для проекций `dacc.rules` и
//! `dacc.allow`; компилятор проверяет ссылки записи и то, что исполнитель
//! долга не брошен.

use crate::schema::not_abandoned;
use crate::WorkState;
use dacc_core::{AdrRef, WorkRef};
use dacc_rules::Measure;

/// Правило о форме дерева: мера и известный долг по ней.
#[derive(Debug)]
pub struct Rule {
    /// Идентификатор: имя файла записи.
    pub id: &'static str,
    /// Решение, из которого выведено правило.
    pub origin: AdrRef,
    /// Что измеряет правило.
    pub measure: Measure,
    /// Известный долг: файлы, уже нарушающие правило.
    pub known: &'static [Known],
}

/// Запись известного долга по правилу.
#[derive(Debug, Clone, Copy)]
pub struct Known {
    /// Путь файла от корня рабочего пространства.
    pub path: &'static str,
    /// Записанная мера файла; ноль не выражает долга.
    pub measure: usize,
    /// Чем долг погашается.
    pub discharge: DebtDischarge,
}

/// Как погашается запись известного долга. Исчерпывающее перечисление: способ
/// `ByDebt` добавит работа `w-typed-discharge` (решение 62), и каждое
/// сопоставление с образцом тогда обязано его назвать.
#[derive(Debug, Clone, Copy)]
pub enum DebtDischarge {
    /// Работа, которая вынесет файл из долга.
    ByWork(WorkRef),
}

/// Исполнитель каждой записи долга правила не брошен. Функция `const`: скан
/// порождает утверждение на каждое правило, и запись долга на снятую или
/// неизвестную работу — ошибка вычисления константы. Поиск закрыт: работа
/// вне свёртки журнала исполнителем не считается.
pub const fn rule_discharges_live(rule: &Rule, states: &[(WorkRef, WorkState)]) -> bool {
    let mut i = 0;
    while i < rule.known.len() {
        let live = match rule.known[i].discharge {
            DebtDischarge::ByWork(work) => not_abandoned(work.as_str(), states),
        };
        if !live {
            return false;
        }
        i += 1;
    }
    true
}

#[cfg(test)]
#[path = "rule_tests.rs"]
mod rule_tests;
