//! Проверка успешного запуска для сценариев на настоящем проекте (работа w-divergence-landing).

use crate::common::Run;

pub(crate) fn ok(run: &Run, what: &str) {
    assert_eq!(run.code, 0, "{what}:\n{}", run.output());
}
