//! Проверка меры `MarkerNear`: у каждого вхождения шаблона лексем есть пометка рядом (решение 68).
//!
//! Мера файла — число вхождений без пометки; известный долг записывается им же и подчиняется
//! тому же двустороннему храповику, что у `ForbiddenPattern` (`forbidden.rs`). Шаблон — тот же
//! шаблон лексем (`pattern.rs`), область — те же пути (`glob.rs`).
//!
//! **Что считается комментарием.** Любой, который пропускает лексер: строчный `//`, документирующие
//! `///` и `//!`, блочный `/* */` (вложенный блочный входит в охватывающий целиком) и
//! документирующие `/** */` и `/*! */`. Документирующий комментарий — тот же комментарий: у
//! `unsafe fn` пометка `# Safety` живёт именно в нём, а `#[doc = "…"]` — не комментарий, а строка
//! атрибута, и пометка в нём не считается. Строка и сырая строка, в том числе с `//` внутри, тоже
//! не комментарий.
//!
//! **Что считается пометкой.** Подстрока текста комментария без ограничителей: ровно, с учётом
//! регистра и пробелов. Начальные `//`, `/*` и конечные `*/` в сравниваемый текст не входят, поэтому
//! пометку, что с них начинается или ими кончается, проверка параметров отвергает (пишут `SAFETY:`,
//! а не `// SAFETY:`); `//` в середине (`https://…`) допустим: в тексте комментария он бывает. Третий знак
//! документирующего комментария (`/`, `!`, `*`) остаётся в тексте. Пометка — одна строка текста
//! без управляющих символов; пустая или из одних пробелов отвергается: ей годился бы любой
//! комментарий.
//!
//! **Что значит «рядом».** Строка пометки — та, на которой стоит она сама: у блочного комментария
//! это строка внутри него, а не строка его начала. Вхождение занимает строки от первого до
//! последнего своего токена. Пометка рядом, если её строка лежит между `первая − window` и
//! `последняя + window` включительно; `window = 0` — только строки вхождения, хвостовой комментарий
//! в их числе. Один комментарий покрывает все вхождения в своём окне.
//!
//! **Граница честная.** Окно считается по строкам файла, а не по структуре кода: пометка у соседнего
//! оператора в окне засчитывается. Элементы под `#[cfg(test)]` из окна не вычитаются: пометка в
//! тестовом модуле в нескольких строках от production-вхождения засчитывается. Смысл пометки
//! проверка не читает: комментарий `// SAFETY:` без причины проходит.

use crate::judge::{lines_phrase, Scoped};
use crate::lexer::Comment;
use crate::measure::{MeasureBuf, MeasureOf};
use crate::pattern::Pattern;
use crate::scan::Parsed;

/// Пометка допустима: непустая, одна строка текста, без ограничителей комментария.
pub(crate) fn check_marker(marker: &str) -> Result<(), String> {
    if marker.trim().is_empty() {
        return Err(
            "marker is empty or blank — name the text a comment must hold, for example `SAFETY:`"
                .to_owned(),
        );
    }
    if marker.chars().any(char::is_control) {
        return Err(
            "marker holds a control character — a marker is one line of plain text".to_owned(),
        );
    }
    let trimmed = marker.trim();
    if trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.ends_with("*/") {
        return Err(
            "marker starts or ends with a comment delimiter (`//`, `/*` or `*/`) — a marker is compared with the text of a comment without them, so write `SAFETY:`, not `// SAFETY:`"
                .to_owned(),
        );
    }
    Ok(())
}

/// Строки (с 1), на которых пометка стоит внутри комментариев, по возрастанию и без повторов.
/// Пометка должна быть допустимой ([`check_marker`]).
pub(crate) fn marker_lines(comments: &[Comment<'_>], marker: &str) -> Vec<usize> {
    let mut lines = Vec::new();
    for comment in comments {
        occurrence_lines(comment, marker, &mut lines);
    }
    // Комментарии идут по тексту, и пометки в них — тоже: повторы стоят подряд.
    lines.dedup();
    lines
}

/// Строки вхождений `marker` в тело комментария: часть тела до вхождения — куски между
/// вхождениями и сами вхождения, их переводы строк прибавляются к строке комментария.
fn occurrence_lines(comment: &Comment<'_>, marker: &str, lines: &mut Vec<usize>) {
    let marker_breaks = marker.matches('\n').count();
    let pieces: Vec<&str> = comment.body.split(marker).collect();
    let mut breaks = 0;
    // Последний кусок идёт за последним вхождением: вхождения нет после него.
    for piece in pieces.iter().take(pieces.len().saturating_sub(1)) {
        breaks += piece.matches('\n').count();
        lines.push(comment.line + breaks);
        breaks += marker_breaks;
    }
}

/// Разобранная мера `MarkerNear`: шаблон и область разбираются раз на правило, а не на файл.
pub(crate) struct Marker {
    pattern: Pattern,
    text: String,
    window: usize,
    scoped: Scoped,
}

impl Marker {
    /// `Ok(None)` — мера не `MarkerNear`; ошибка — параметры не разбираются (правило, собранное
    /// руками, а не разбором проекции).
    pub(crate) fn compile(measure: &MeasureBuf) -> Result<Option<Marker>, String> {
        let MeasureOf::MarkerNear {
            pattern,
            marker,
            window,
            scope,
            production_only,
        } = measure
        else {
            return Ok(None);
        };
        measure.validate()?;
        Ok(Some(Marker {
            pattern: Pattern::parse(pattern)?,
            text: marker.clone(),
            window: *window,
            scoped: Scoped::new(scope, *production_only)?,
        }))
    }

    /// Первые строки вхождений без пометки рядом в файле `rel` (от каталога крейта). `None` —
    /// правило файл не смотрит: он вне области либо тестовый при `production_only`.
    /// `Some(пусто)` — смотрит, вхождений без пометки нет.
    pub(crate) fn hits(&self, rel: &str, test_path: bool, file: &Parsed<'_>) -> Option<Vec<usize>> {
        if !self.scoped.sees(rel, test_path, file) {
            return None;
        }
        let marked = marker_lines(&file.comments, &self.text);
        let spans = self.pattern.spans(file, self.scoped.production_only());
        Some(
            spans
                .into_iter()
                .filter(|&(first, last)| {
                    let from = first.saturating_sub(self.window);
                    let to = last.saturating_add(self.window);
                    let next = marked.partition_point(|&line| line < from);
                    marked.get(next).is_none_or(|&line| line > to)
                })
                .map(|(first, _)| first)
                .collect(),
        )
    }

    /// Описание нарушения для вердикта: шаблон, пометка, окно и строки вхождений.
    pub(crate) fn describe(&self, lines: &[usize]) -> String {
        format!(
            "pattern `{}` without marker `{}` within {} {} at {}",
            self.pattern.display(),
            self.text,
            self.window,
            if self.window == 1 { "line" } else { "lines" },
            lines_phrase(lines)
        )
    }
}
