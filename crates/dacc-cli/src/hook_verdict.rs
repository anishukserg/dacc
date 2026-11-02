//! Проза вердикта внешней калитки для хука pre-commit: из машинной строки
//! JSON — человекочитаемая строка GATE, и отказ печатается отказом (работа
//! w-hook-verdict-prose).

/// Строка `fix:` для отказа калитки по строке прозы `GATE FAIL: …`: пусто для
/// успеха и для шага без механического исправления.
pub(crate) fn fix_line(prose: &str) -> Option<String> {
    let (step, code) = crate::cause::gate_fail(prose)?;
    crate::render::fix_line(code?, &step)
}

/// Короткий человекочитаемый вердикт из JSON-вердикта внешней калитки: проза
/// для терминала и доказательства, структура уходит отдельно.
pub(crate) fn prose_from_json(json: &str) -> String {
    let number = |key: &str| {
        let needle = format!("\"{key}\":");
        json.find(&needle)
            .and_then(|at| json[at + needle.len()..].split([',', '}']).next())
            .and_then(|value| value.parse::<usize>().ok())
    };
    // Отказ печатается отказом (работа w-hook-verdict-prose): шаг и код из JSON.
    if json.starts_with("{\"ok\":false") {
        let text = |key: &str| json_string(json, key).unwrap_or_else(|| "?".to_owned());
        return format!("GATE FAIL: {} [{}]", text("step"), text("code"));
    }
    // Ярус записей называет себя в вердикте (ADR-2026-077), остальные — нет.
    let tier = if json.contains("\"tier\":\"records\"") {
        "records tier: "
    } else {
        ""
    };
    match (number("passed"), number("total")) {
        (Some(passed), Some(total)) => format!("GATE OK ({tier}{passed} of {total})"),
        _ => "GATE OK".to_owned(),
    }
}

/// Строковое значение ключа плоского JSON калитки с раскрытыми `\"` и `\\`.
fn json_string(json: &str, key: &str) -> Option<String> {
    let rest = &json[json.find(&format!("\"{key}\":\""))? + key.len() + 4..];
    let (mut out, mut chars) = (String::new(), rest.chars());
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => out.push(chars.next()?),
            c => out.push(c),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::prose_from_json;

    #[test]
    fn the_prose_names_the_records_tier_and_leaves_the_others_as_they_were() {
        assert_eq!(
            prose_from_json("{\"ok\":true,\"passed\":14,\"total\":14,\"tier\":\"records\",\"packages\":[\"reg\"]}"),
            "GATE OK (records tier: 14 of 14)"
        );
        assert_eq!(
            prose_from_json("{\"ok\":true,\"passed\":16,\"total\":16,\"attacks\":20}"),
            "GATE OK (16 of 16)"
        );
    }
}
