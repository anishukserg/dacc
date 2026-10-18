//! Запись правила о форме дерева (решения 56 и 60, срез s-rules-entry).
//!
//! Правило — мера и список известного долга: путь, записанная мера и то, чем
//! долг погашается: работа DACC или открытый долг продукта (решение 62).
//! Записи нужны скану для проекций `dacc.rules` и `dacc.allow`; компилятор
//! проверяет ссылки записи и то, что исполнитель долга жив.

use crate::schema::{not_abandoned, slug_eq};
use crate::WorkState;
use dacc_core::{AdrRef, DebtRef, DebtStatus, WorkRef};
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
    /// Закрепления правила `PatternInventory`: путь файла от корня рабочего пространства и
    /// допустимое число вхождений шаблона в нём. Закрепление не долг: исполнителя у него нет, и
    /// `debt_capacity` его не считает. Пусто у остальных мер. В записи `rule!` поле необязательно
    /// и пишется последним, после `known`.
    pub inventory: &'static [(&'static str, usize)],
    /// Члены, в которых правило действует: имена пакетов из снимка рабочего пространства; пусто — во
    /// всех. Годится любой мере, что судит крейт. В записи `rule!` поле необязательно и пишется после
    /// `known` и `inventory`.
    pub members: &'static [&'static str],
    /// Область у мер без собственной области (`FileLines`, `FileBytes`, `NoModRs`, `NoPartFiles`,
    /// `NoNumberedParts`, `TestLocality`): шаблоны путей от каталога члена; пусто — все файлы. У мер
    /// с собственной областью (`ForbiddenPattern`, `MarkerNear`, `PatternInventory`) область —
    /// параметр меры, и поле пусто. В записи `rule!` поле необязательно и пишется после `members`.
    pub scope: &'static [&'static str],
    /// Тестовые пути: шаблоны путей от каталога члена, которые правило считает тестовыми вдобавок к
    /// встроенным (каталог `tests/`, `tests.rs`, `*_tests.rs`); только включающие, пусто — одна
    /// встроенная классификация. Поле берут `FileLines` (тестовый предел), `TestLocality` и меры с
    /// шаблоном при `production_only`; остальные меры его отказывают. В записи `rule!` поле
    /// необязательно и пишется последним.
    pub tests: &'static [&'static str],
}

/// Запись известного долга по правилу.
#[derive(Debug, Clone, Copy)]
pub struct Known {
    /// Путь файла от корня рабочего пространства; у правила с мерой графа — манифест члена
    /// (`crates/x/Cargo.toml`).
    pub path: &'static str,
    /// Записанная мера файла: строки, число объявлений или, у `ForbiddenPattern`, число
    /// вхождений шаблона, у `MarkerNear` — число вхождений без пометки рядом, у `RequiredAttr` —
    /// единица на корневой файл без требуемого атрибута, а у меры графа — единица на манифест
    /// члена; ноль не выражает долга.
    pub measure: usize,
    /// Чем долг погашается.
    pub discharge: DebtDischarge,
}

/// Как погашается запись известного долга (решение 62): работой плана DACC или
/// записью реестра долга продукта. Исчерпывающее перечисление: каждое
/// сопоставление с образцом обязано назвать оба способа. Строкового способа
/// нет: ссылка на несуществующую работу или долг не компилируется.
#[derive(Debug, Clone, Copy)]
pub enum DebtDischarge {
    /// Работа, которая вынесет файл из долга.
    ByWork(WorkRef),
    /// Запись реестра долга продукта (модуль `debt` скана); долг обязан быть открытым.
    ByDebt(DebtRef),
}

/// Открыт ли долг продукта по таблице статусов `debt::STATUS`. Поиск закрыт:
/// идентификатор вне таблицы — расхождение с файлом `debt_ids` — открытым не
/// считается. Функция `const`: скан порождает утверждение на каждое погашение
/// долгом, и закрытый долг называет само сообщение сборки.
pub const fn debt_is_open(debt: DebtRef, statuses: &[(DebtRef, DebtStatus)]) -> bool {
    let mut i = 0;
    while i < statuses.len() {
        if slug_eq(debt.as_str(), statuses[i].0.as_str()) {
            return matches!(statuses[i].1, DebtStatus::Open);
        }
        i += 1;
    }
    false
}

/// Исполнитель каждой записи долга правила жив: работа не брошена, долг
/// продукта открыт. Функция `const`: скан порождает утверждение на каждое
/// правило, и запись долга на снятую или неизвестную работу либо на закрытый
/// или неизвестный долг — ошибка вычисления константы. Поиск закрыт: работа
/// вне свёртки журнала и долг вне таблицы статусов исполнителем не считаются.
pub const fn rule_discharges_live(
    rule: &Rule,
    states: &[(WorkRef, WorkState)],
    debts: &[(DebtRef, DebtStatus)],
) -> bool {
    let mut i = 0;
    while i < rule.known.len() {
        let live = match rule.known[i].discharge {
            DebtDischarge::ByWork(work) => not_abandoned(work.as_str(), states),
            DebtDischarge::ByDebt(debt) => debt_is_open(debt, debts),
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
