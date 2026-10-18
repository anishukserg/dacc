//! Предмет шагов калитки (решение 59): форма, поведение или переход.
//!
//! Одна таблица на два читателя — машинный контракт `help --format json` и
//! отчёт `survey`. Предмет задаёт место исполнителя: форму судил бы
//! компилятор, поведение требует запуска кода, переход — пары состояний и
//! автора. Шаг о форме, исполняемый калиткой, а не компилятором, — названный
//! долг, и отчёт перечисляет такие шаги отдельно.

/// Предмет правила или шага.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Subject {
    /// Форма дерева: типы, связи, раскладка, размеры, ссылки документов.
    Form,
    /// Поведение: нужен запуск кода.
    Behaviour,
    /// Переход: нужна пара состояний и автор.
    Transition,
}

impl Subject {
    /// Все предметы в порядке отчёта.
    pub(crate) const ALL: [Subject; 3] = [Subject::Form, Subject::Behaviour, Subject::Transition];

    /// Имя предмета в машинном контракте.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Subject::Form => "form",
            Subject::Behaviour => "behaviour",
            Subject::Transition => "transition",
        }
    }
}

/// Шаги калитки в порядке выполнения: номер совпадает с перечнем в
/// документации модуля `gate`. Шаг 5 — снимок рабочего пространства вместе с
/// проекциями правил.
pub(crate) const STEPS: [(&str, Subject); 19] = [
    ("external-names", Subject::Form),
    ("markdown-links", Subject::Form),
    ("journal", Subject::Transition),
    ("directives", Subject::Form),
    ("workspace", Subject::Form),
    ("rules", Subject::Form),
    ("changelog", Subject::Form),
    ("intake", Subject::Transition),
    ("levels", Subject::Form),
    ("project-command", Subject::Behaviour),
    ("fmt", Subject::Form),
    ("clippy", Subject::Form),
    ("tests", Subject::Behaviour),
    ("code-probe", Subject::Behaviour),
    ("attacks", Subject::Behaviour),
    ("docs", Subject::Form),
    ("msrv-build", Subject::Behaviour),
    ("msrv-attacks", Subject::Behaviour),
    ("deny", Subject::Form),
];

/// Сколько шагов у предмета.
pub(crate) fn count(subject: Subject) -> usize {
    STEPS.iter().filter(|(_, s)| *s == subject).count()
}

/// Имена шагов о форме: калитка исполняет их вне компилятора.
pub(crate) fn form_outside_compiler() -> Vec<&'static str> {
    STEPS
        .iter()
        .filter(|(_, subject)| *subject == Subject::Form)
        .map(|(name, _)| *name)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_subject_has_a_step_and_the_table_is_the_whole_gate() {
        let total: usize = Subject::ALL.iter().map(|s| count(*s)).sum();
        assert_eq!(total, STEPS.len());
        assert!(Subject::ALL.iter().all(|s| count(*s) > 0));
    }
}
