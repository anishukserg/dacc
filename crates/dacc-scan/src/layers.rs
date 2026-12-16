//! Имена слоёв в порождённом коде (решение 76, работа w-registry-one-include).
//!
//! Порождённый код называет крейты слоёв прямо: `dacc_core::AdrRef`,
//! `::dacc_knowledge::DocStatus`, `dacc_work::WorkState`. Реестр, у которого
//! единственная зависимость — фасад `dacc`, этих имён не разрешает: транзитивный
//! крейт ему не виден, а `use` в корне не доходит до вложенных модулей. Поэтому
//! в режиме фасада текст переписывается перед записью: идентификатор слоя в
//! начале пути становится `::dacc::__layers::<слой>`, а фасад держит эти слои в
//! скрытом модуле `__layers`.
//!
//! Режим выбирает точка входа, а не догадка по манифесту: `dacc_scan::emit_registry`
//! остаётся прямой и не переписывает ничего, `dacc::emit_registry` вызывает скрытую
//! функцию скана с режимом фасада.
//!
//! Перепись идёт по лексемам (`proc_macro2`), а правится исходный текст по
//! байтовым границам лексем: комментарии, расположение и проза порождённого кода
//! остаются прежними. Строковые литералы — одна лексема, внутрь они не заходят.

use crate::ScanError;
use proc_macro2::{Ident, LineColumn, Spacing, Span, TokenStream, TokenTree};
use std::ops::Range;

/// Как порождённый код называет крейты слоёв.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layers {
    /// Прямо: `dacc_core::…`. У реестра есть зависимость от каждого слоя.
    Direct,
    /// Через фасад: `::dacc::__layers::dacc_core::…`. У реестра одна зависимость — `dacc`.
    Facade,
}

/// Крейты слоёв, которые называет порождённый код. Ровно их держит скрытый модуль
/// `dacc::__layers`: слой, названный шаблоном и не стоящий здесь, остаётся в порождённом
/// тексте прямым именем, и реестр на одном фасаде его не соберёт. Таблицу читает тест фасада,
/// поэтому она выходит скрытым именем скана.
pub const LAYER_CRATES: [&str; 3] = ["dacc_core", "dacc_knowledge", "dacc_work"];

/// Путь к модулю слоёв фасада; за ним идёт имя слоя.
const FACADE_LAYERS: &str = "::dacc::__layers::";

/// Служебные слова: идентификатор перед `::` из их числа не продолжает путь
/// (`use ::dacc_core::X`, `as ::dacc_core::X`), в отличие от имени сегмента.
const KEYWORDS: &[&str] = &[
    "as", "async", "await", "box", "break", "const", "continue", "dyn", "else", "enum", "extern",
    "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "static", "struct", "trait", "try", "type", "unsafe", "use", "where", "while",
    "yield", "do", "final", "macro", "override", "priv", "virtual",
];

/// Переписывает порождённый текст `text` для реестра на одном фасаде. `file` называет файл в
/// отказе: текст, который не лексируется, — ошибка, а не молчаливый пропуск.
pub(crate) fn rewrite(text: &str, file: &str) -> Result<String, ScanError> {
    let stream = text.parse::<TokenStream>().map_err(|error| {
        ScanError::parse(
            file,
            format!(
                "the generated text is not lexed, so its layer names cannot be rewritten: {error}"
            ),
        )
    })?;
    // Место лексемы, не лежащее в тексте, — расхождение лексера с текстом, а не рабочая ветка:
    // оно отказ, а не паника на срезе.
    let outside = || {
        ScanError::parse(
            file,
            "a token lies outside the generated text, so its layer name cannot be rewritten",
        )
    };
    let offsets = Offsets::new(text);
    let mut edits = Vec::new();
    collect(stream, &offsets, &mut edits).ok_or_else(outside)?;
    let mut out = String::with_capacity(text.len() + edits.len() * 24);
    let mut done = 0;
    for (range, layer) in edits {
        out.push_str(text.get(done..range.start).ok_or_else(outside)?);
        // `x:dacc_core::T` без пробела стало бы `x:::dacc…`: лексер прочёл бы `::` и `:`.
        if text.get(..range.start).ok_or_else(outside)?.ends_with(':') {
            out.push(' ');
        }
        out.push_str(FACADE_LAYERS);
        out.push_str(layer);
        done = range.end;
    }
    out.push_str(text.get(done..).ok_or_else(outside)?);
    Ok(out)
}

/// Байтовые границы лексем по их строке и столбцу. `proc_macro2` называет место строкой с
/// единицы и столбцом в символах; `Span::byte_range` дал бы границы сразу, но его нет у прежних
/// версий `proc-macro2`, а скан объявляет только `1`. Строка и столбец есть у всех.
struct Offsets<'a> {
    text: &'a str,
    /// Смещение начала каждой строки; строки считаются по `\n`, как их считает `proc_macro2`.
    line_starts: Vec<usize>,
}

impl<'a> Offsets<'a> {
    fn new(text: &'a str) -> Self {
        let line_starts = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(at, _)| at + 1))
            .collect();
        Self { text, line_starts }
    }

    /// Смещение места в тексте; `None` — место вне текста.
    fn at(&self, place: LineColumn) -> Option<usize> {
        let start = *self.line_starts.get(place.line.checked_sub(1)?)?;
        let line = self.text.get(start..)?;
        Some(
            start
                + line
                    .char_indices()
                    .nth(place.column)
                    .map_or(line.len(), |(offset, _)| offset),
        )
    }

    fn range(&self, span: Span) -> Option<Range<usize>> {
        Some(self.at(span.start())?..self.at(span.end())?)
    }
}

/// Правки потока в порядке текста: диапазон исходного текста и имя слоя, которое его заменяет.
/// `None` — место лексемы вне текста.
fn collect(
    stream: TokenStream,
    offsets: &Offsets<'_>,
    edits: &mut Vec<(Range<usize>, &'static str)>,
) -> Option<()> {
    let tokens: Vec<TokenTree> = stream.into_iter().collect();
    for (at, token) in tokens.iter().enumerate() {
        match token {
            TokenTree::Group(group) => collect(group.stream(), offsets, edits)?,
            TokenTree::Ident(ident) => collect_ident(&tokens, at, ident, offsets, edits)?,
            _ => {}
        }
    }
    Some(())
}

/// Правка для идентификатора `ident` на месте `at`, если он называет слой в начале пути.
fn collect_ident(
    tokens: &[TokenTree],
    at: usize,
    ident: &Ident,
    offsets: &Offsets<'_>,
    edits: &mut Vec<(Range<usize>, &'static str)>,
) -> Option<()> {
    let Some(layer) = LAYER_CRATES.iter().find(|layer| ident == *layer) else {
        return Some(());
    };
    if !is_colon_colon(tokens, at + 1) {
        return Some(());
    }
    let range = offsets.range(ident.span())?;
    if is_colon_colon(tokens, at.wrapping_sub(2)) {
        // Ведущее `::` — часть пути: если до него стоит имя, это сегмент чужого пути.
        if continues_path(tokens, at.wrapping_sub(2)) {
            return Some(());
        }
        let start = offsets.range(tokens.get(at.wrapping_sub(2))?.span())?.start;
        edits.push((start..range.end, layer));
    } else if !is_method_call(tokens, at) {
        edits.push((range, layer));
    }
    Some(())
}

/// Стоят ли на `at` и следом две двоеточия `::`: первое склеено со вторым.
fn is_colon_colon(tokens: &[TokenTree], at: usize) -> bool {
    matches!(tokens.get(at), Some(TokenTree::Punct(first))
        if first.as_char() == ':' && first.spacing() == Spacing::Joint)
        && matches!(tokens.get(at + 1), Some(TokenTree::Punct(second)) if second.as_char() == ':')
}

/// Продолжает ли `::` на `colons` путь, начатый раньше: перед ним имя сегмента или закрытые
/// обобщённые аргументы. Служебное слово (`use`, `as`), стрелка и любой другой знак путь не
/// продолжают: `::` после них — ведущее.
fn continues_path(tokens: &[TokenTree], colons: usize) -> bool {
    let Some(before) = colons.checked_sub(1).and_then(|at| tokens.get(at)) else {
        return false;
    };
    match before {
        TokenTree::Ident(ident) => !KEYWORDS.contains(&ident.to_string().as_str()),
        TokenTree::Punct(close) if close.as_char() == '>' => {
            // `->` и `=>` кончаются тем же знаком, но обобщённых аргументов не закрывают.
            !matches!(
                colons.checked_sub(2).and_then(|at| tokens.get(at)),
                Some(TokenTree::Punct(arrow))
                    if matches!(arrow.as_char(), '-' | '=') && arrow.spacing() == Spacing::Joint
            )
        }
        _ => false,
    }
}

/// Стоит ли слой после одиночной точки: `x.dacc_core::<u8>()` вызывает метод, а не называет
/// крейт. Две точки подряд — диапазон, и после него путь начинается.
fn is_method_call(tokens: &[TokenTree], at: usize) -> bool {
    let dot = |at: Option<usize>| {
        at.and_then(|at| tokens.get(at))
            .and_then(|token| match token {
                TokenTree::Punct(punct) if punct.as_char() == '.' => Some(punct.spacing()),
                _ => None,
            })
    };
    match dot(at.checked_sub(1)) {
        Some(_) => dot(at.checked_sub(2)) != Some(Spacing::Joint),
        None => false,
    }
}

#[cfg(test)]
#[path = "layers_tests.rs"]
mod tests;
