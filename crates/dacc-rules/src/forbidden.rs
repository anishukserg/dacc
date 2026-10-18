//! Проверка меры `ForbiddenPattern`: шаблон лексем запрещён в файлах области (решение 68).
//!
//! Мера файла — число вхождений. Известный долг файла записывается этим числом и работает как
//! у остальных мер: больше записанного — ошибка, меньше — устаревшая запись, тоже ошибка.
//! Файл вне области правилом не смотрится, поэтому запись долга на него — запись на файл,
//! которого правило не сканирует. То же с тестовым файлом при `production_only`.

use crate::glob::Scope;
use crate::measure::{MeasureBuf, MeasureOf};
use crate::pattern::Pattern;
use crate::scan::Parsed;

/// Сколько номеров строк называет сообщение, прежде чем свернуть остаток.
const NAMED_LINES: usize = 10;

/// Разобранная мера `ForbiddenPattern`: шаблон и область разбираются раз на правило, а не на файл.
pub(crate) struct Forbidden {
    pattern: Pattern,
    scope: Scope,
    production_only: bool,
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
        Ok(Some(Forbidden {
            pattern: Pattern::parse(pattern)?,
            scope: Scope::parse(scope)?,
            production_only: *production_only,
        }))
    }

    /// Строки вхождений в файле `rel` (от каталога крейта). `None` — правило файл не смотрит:
    /// он вне области либо тестовый при `production_only`. `Some(пусто)` — смотрит, вхождений нет.
    pub(crate) fn hits(&self, rel: &str, test_path: bool, file: &Parsed<'_>) -> Option<Vec<usize>> {
        if !self.scope.contains(rel) {
            return None;
        }
        if self.production_only && (test_path || file.analysis.whole_file_test) {
            return None;
        }
        Some(self.pattern.occurrences(file, self.production_only))
    }

    /// Описание нарушения для вердикта: шаблон и строки вхождений.
    pub(crate) fn describe(&self, lines: &[usize]) -> String {
        let named: Vec<String> = lines
            .iter()
            .take(NAMED_LINES)
            .map(usize::to_string)
            .collect();
        let more = lines.len().saturating_sub(NAMED_LINES);
        let (noun, tail) = (
            if lines.len() == 1 { "line" } else { "lines" },
            if more > 0 {
                format!(", and {more} more")
            } else {
                String::new()
            },
        );
        format!(
            "pattern `{}` forbidden at {noun} {}{tail}",
            self.pattern.display(),
            named.join(", ")
        )
    }
}
