//! Форма строк ответов: JSON — [`crate::format::string`], XML —
//! [`xml_string`], потолки ответов — [`cap_text`]. Один экземпляр каждой
//! формы на инструмент (работа w-access-split).

use crate::record;

/// Строка JSON — единственная форма экранирования инструмента
/// [`crate::format::string`]: управляющие символы и метасимволы обрабатываются
/// в одном месте.
pub(crate) use crate::format::string as json_string;

/// Потолок ответа map (RFC-0003): 8 КБ независимо от размера проекта.
#[dacc_derive::doc_anchor(id = "map-limit")]
pub(crate) const MAP_LIMIT: usize = 8192;

/// Потолок ответа state (RFC-0003): 2 КБ.
#[dacc_derive::doc_anchor(id = "state-limit")]
pub(crate) const STATE_LIMIT: usize = 2048;

/// Потолок ответа читающей команды слоя доступа (RFC-0004, решение 73): 8 КБ
/// в байтах, а не в символах. Он у show, refs, find, brief, where, digest и run;
/// map, ls и state держат свои потолки выше. Усечение всегда названо, а
/// `--full` потолок снимает.
#[dacc_derive::doc_anchor(id = "access-limit")]
pub(crate) const ACCESS_LIMIT: usize = 8192;

/// Сколько ответа показано: первые `shown` из `total` элементов. Элемент у
/// каждой команды свой (строка записи, связь, совпадение, запись digest), но
/// поля `shown`, `total` и `truncated` называют его одинаково.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cut {
    pub(crate) shown: usize,
    pub(crate) total: usize,
}

impl Cut {
    pub(crate) fn truncated(self) -> bool {
        self.shown < self.total
    }

    /// Сколько отброшено.
    pub(crate) fn dropped(self) -> usize {
        self.total - self.shown
    }

    /// Поля машинного ответа: `"shown": X, "total": Y, "truncated": b`.
    pub(crate) fn json(self) -> String {
        format!(
            "\"shown\": {}, \"total\": {}, \"truncated\": {}",
            self.shown,
            self.total,
            self.truncated()
        )
    }
}

/// Потолок ответа: [`ACCESS_LIMIT`] либо ничего, когда потолок снят (`--full`).
pub(crate) fn limit(full: bool) -> usize {
    if full {
        usize::MAX
    } else {
        ACCESS_LIMIT
    }
}

/// Ответ, который собирается уже усечённым: наибольшее число первых элементов,
/// при котором готовый ответ `render` укладывается в `limit` байт, и сам ответ.
/// Мерой служит длина готового ответа, а не оценка частей, поэтому подвал
/// усечения и экранирование учтены. Полный ответ берётся, если влезает; иначе
/// ищется наибольшее усечение, а не первое попавшееся. Не влезает и пустое
/// усечение — остаётся оно: его размер задают лишь части, которые команда
/// ужимает сама.
#[dacc_derive::doc_anchor(id = "access-budget-fit")]
pub(crate) fn fit(total: usize, limit: usize, render: impl Fn(Cut) -> String) -> String {
    let whole = render(Cut {
        shown: total,
        total,
    });
    if whole.len() <= limit {
        return whole;
    }
    let cut = |shown| Cut { shown, total };
    // Длина ответа растёт с числом элементов: двоичный поиск наибольшего
    // числа, которое влезает.
    let (mut low, mut high) = (0, total.saturating_sub(1));
    while low < high {
        let middle = low + (high - low).div_ceil(2);
        if render(cut(middle)).len() <= limit {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    // Длина не строго монотонна (число в подвале меняет разрядность): поиск
    // проверяется, а не принимается на веру.
    loop {
        let out = render(cut(low));
        if out.len() <= limit || low == 0 {
            return out;
        }
        low -= 1;
    }
}

/// Текст не длиннее `max` байт: обрезка идёт по границе символа, а не байта, и
/// названа многоточием. Многобайтовый символ не разрезается.
#[dacc_derive::doc_anchor(id = "access-clip")]
pub(crate) fn clip(text: &str, max: usize) -> String {
    const MARK: &str = "…";
    if text.len() <= max {
        return text.to_owned();
    }
    let mut end = max.saturating_sub(MARK.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{MARK}", &text[..end])
}

/// Строка XML с экранированием разметки в атрибутах (работа
/// w-xml-wellformed): запрещённые управляющие символы XML 1.0 заменяются
/// пробелом — как вывод журнала, — чтобы ответ оставался пригодным парсеру.
pub(crate) fn xml_string(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '&' => out.push_str(concat!("&", "amp;")),
            '<' => out.push_str(concat!("&", "lt;")),
            '>' => out.push_str(concat!("&", "gt;")),
            '"' => out.push_str(concat!("&", "quot;")),
            '\'' => out.push_str(concat!("&", "apos;")),
            c if u32::from(c) < 0x20 && c != '\t' && c != '\n' && c != '\r' => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Явное усечение текста до потолка: ответ не превышает limit, и усечение
/// названо строкой, а не молчанием.
#[dacc_derive::doc_anchor(id = "explicit-truncation")]
pub(crate) fn cap_text(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_owned();
    }
    let total = text.lines().count();
    let mut out = String::new();
    for (index, line) in text.lines().enumerate() {
        if out.len() + line.len() + 64 > limit {
            out.push_str(&format!("truncated: {index} of {total} lines\n"));
            return out;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Ответ сбоя машинному контракту (работа w-legitimate-failure): законный
/// отказ отличается от сбоя полем legitimate — сбой отвечает, а не падает
/// молча.
#[dacc_derive::doc_anchor(id = "failure-field")]
pub(crate) fn error_json(reason: &str) -> String {
    format!(
        "{{\"schema\": \"dacc-error\", \"legitimate\": false, \"reason\": {}}}",
        json_string(reason)
    )
}

/// Имена подсистем из поля `&[taxon!(Subsystem, X), …]`.
pub(super) fn subsystems_in(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = value;
    let marker = "taxon!(Subsystem, ";
    while let Some(at) = rest.find(marker) {
        let after = &rest[at + marker.len()..];
        let Some(end) = after.find(')') else { break };
        let name = after[..end].trim().to_owned();
        if !name.is_empty() && !out.contains(&name) {
            out.push(name);
        }
        rest = &after[end + 1..];
    }
    out
}

/// Строковые литералы списка `&["…", "…"]` (без вложенных кавычек и escape).
pub(super) fn quoted_strings(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = value;
    while let Some(start) = rest.find('"') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('"') else { break };
        out.push(after[..end].to_owned());
        rest = &after[end + 1..];
    }
    out
}

/// Идентификаторы `doc_anchor(id = "…")` текста файла. Комментарий разметки не несёт: снятие идёт
/// до поиска, и `doc_anchor` в тексте документа не выдаётся за якорь кода (работа
/// w-access-answers).
pub(super) fn anchors_in(text: &str) -> Vec<String> {
    let text = record::strip_comments(text);
    let mut out = Vec::new();
    let mut rest = text.as_str();
    while let Some(at) = rest.find("doc_anchor(") {
        let end = rest[at..].find(")]").map_or(rest.len(), |close| at + close);
        let segment = &rest[at..end];
        if let Some(id_at) = segment.find("id = \"") {
            let after = &segment[id_at + 6..];
            if let Some(close) = after.find('"') {
                out.push(after[..close].to_owned());
            }
        }
        rest = &rest[end..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Имена подсистем извлекаются из поля `subsystems` и не дублируются.
    #[test]
    fn reads_subsystems_without_duplicates() {
        let value =
            "&[taxon!(Subsystem, Knowledge), taxon!(Subsystem, Work), taxon!(Subsystem, Knowledge)]";
        assert_eq!(
            subsystems_in(value),
            vec!["Knowledge".to_owned(), "Work".to_owned()]
        );
    }

    /// Ответ, который влезает, остаётся целым: ни подвала, ни усечения.
    #[test]
    fn fit_keeps_a_whole_answer_that_fits() {
        let render = |cut: Cut| format!("{}|{}", "ab".repeat(cut.shown), cut.truncated());
        assert_eq!(fit(3, 100, render), "ababab|false");
        assert_eq!(fit(0, 100, render), "|false");
    }

    /// Усечение берёт наибольшее число элементов, которое влезает по готовой
    /// длине ответа, а не по оценке частей: подвал и цифры в нём учтены.
    #[test]
    fn fit_takes_the_largest_cut_that_fits_the_finished_answer() {
        let render = |cut: Cut| {
            let mut out = "ab".repeat(cut.shown);
            if cut.truncated() {
                out.push_str(&format!("[{} of {}]", cut.shown, cut.total));
            }
            out
        };
        for limit in 20..200 {
            let out = fit(1000, limit, render);
            assert!(out.len() <= limit, "{limit}: {out}");
            // Одним элементом больше уже не влезло бы.
            let more = out.matches("ab").count() + 1;
            assert!(
                render(Cut {
                    shown: more,
                    total: 1000
                })
                .len()
                    > limit,
                "{limit}: {out}"
            );
        }
        // Влезает лишь пустое усечение — оно и остаётся, а не вылезает за потолок.
        assert_eq!(fit(5, 3, render), "[0 of 5]");
    }

    /// Многобайтовый символ не разрезается на любой границе.
    #[test]
    fn clip_never_cuts_a_character() {
        let text = "жёлтый ✓ 日本語 текст";
        for max in 0..text.len() + 3 {
            let out = clip(text, max);
            assert!(out.len() <= max.max(3), "{max}: {out}");
            assert!(out == text || out.ends_with('…'), "{max}: {out}");
        }
        assert_eq!(clip("жж", 4), "жж");
        assert_eq!(clip("жжж", 5), "ж…");
    }

    /// Строковые литералы списка читаются все, по порядку.
    #[test]
    fn reads_all_quoted_strings() {
        let value = "&[\"первый\", \"второй\"]";
        assert_eq!(
            quoted_strings(value),
            vec!["первый".to_owned(), "второй".to_owned()]
        );
    }
}
