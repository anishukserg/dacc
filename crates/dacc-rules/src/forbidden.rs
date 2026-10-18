//! Проверка меры `ForbiddenPattern`: шаблон лексем запрещён в файлах области (решение 68).
//!
//! Мера файла — число вхождений. Известный долг файла записывается этим числом и работает как
//! у остальных мер: больше записанного — ошибка, меньше — устаревшая запись, тоже ошибка.
//! Файл вне области правилом не смотрится, поэтому запись долга на него — запись на файл,
//! которого правило не сканирует. То же с тестовым файлом при `production_only`.

use crate::judge::{lines_phrase, Scoped};
use crate::measure::{MeasureBuf, MeasureOf};
use crate::pattern::Pattern;
use crate::scan::Parsed;

/// Разобранная мера `ForbiddenPattern`: шаблон и область разбираются раз на правило, а не на файл.
pub(crate) struct Forbidden {
    pattern: Pattern,
    scoped: Scoped,
}

impl Forbidden {
    /// `Ok(None)` — мера не `ForbiddenPattern`; ошибка — параметры не разбираются (правило,
    /// собранное руками, а не разбором проекции).
    pub(crate) fn compile(measure: &MeasureBuf) -> Result<Option<Forbidden>, String> {
        let MeasureOf::ForbiddenPattern {
            pattern,
            scope,
            production_only,
        } = measure
        else {
            return Ok(None);
        };
        measure.validate()?;
        Forbidden::new(pattern, scope, *production_only).map(Some)
    }

    /// Судья шаблона в области: его же берёт `PatternInventory` (`inventory.rs`), которому нужны
    /// те же вхождения.
    pub(crate) fn new(
        pattern: &str,
        scope: &[String],
        production_only: bool,
    ) -> Result<Forbidden, String> {
        Ok(Forbidden {
            pattern: Pattern::parse(pattern)?,
            scoped: Scoped::new(scope, production_only)?,
        })
    }

    /// Шаблон в каноническом виде для сообщений.
    pub(crate) fn pattern_display(&self) -> String {
        self.pattern.display()
    }

    /// Строки вхождений в файле `rel` (от каталога крейта). `None` — правило файл не смотрит:
    /// он вне области либо тестовый при `production_only`. `Some(пусто)` — смотрит, вхождений нет.
    pub(crate) fn hits(&self, rel: &str, test_path: bool, file: &Parsed<'_>) -> Option<Vec<usize>> {
        if !self.scoped.sees(rel, test_path, file) {
            return None;
        }
        Some(
            self.pattern
                .occurrences(file, self.scoped.production_only()),
        )
    }

    /// Описание нарушения для вердикта: шаблон и строки вхождений.
    pub(crate) fn describe(&self, lines: &[usize]) -> String {
        format!(
            "pattern `{}` forbidden at {}",
            self.pattern_display(),
            lines_phrase(lines)
        )
    }
}
