//! Поиск вызова `check_crate!(` в тексте: общий для шага правил калитки и
//! проверки ослабления правил.

use dacc_scan::record_text::skip_literal;

/// Есть ли в тексте вызов `check_crate!(` вне комментариев и литералов.
/// Лексика по тексту: вложенные блочные комментарии, строки, сырые строки и
/// символы обходятся; имя с приставкой (`my_check_crate!(`) — не вызов.
pub(crate) fn calls_check_crate(text: &str) -> bool {
    const CALL: &[char] = &[
        'c', 'h', 'e', 'c', 'k', '_', 'c', 'r', 'a', 't', 'e', '!', '(',
    ];
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            let mut depth = 1;
            i += 2;
            while i < chars.len() && depth > 0 {
                match (chars[i], chars.get(i + 1)) {
                    ('/', Some('*')) => {
                        depth += 1;
                        i += 2;
                    }
                    ('*', Some('/')) => {
                        depth -= 1;
                        i += 2;
                    }
                    _ => i += 1,
                }
            }
        } else if let Some(end) = skip_literal(&chars, i) {
            i = end;
        } else if chars[i..].starts_with(CALL)
            && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_'))
        {
            return true;
        } else {
            i += 1;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::calls_check_crate;

    #[test]
    fn the_call_is_found_only_in_code() {
        assert!(calls_check_crate("dacc::check_crate!();"));
        assert!(calls_check_crate("dacc_rules_macro::check_crate!();\n"));
        assert!(calls_check_crate("// x\ncheck_crate!()"));
        assert!(!calls_check_crate("// dacc::check_crate!();"));
        assert!(!calls_check_crate("/* a /* b */ check_crate!( */"));
        assert!(!calls_check_crate("let s = \"check_crate!(\";"));
        assert!(!calls_check_crate("let s = r#\"check_crate!(\"#;"));
        assert!(!calls_check_crate("let c = '\"'; // check_crate!("));
        assert!(!calls_check_crate("my_check_crate!();"));
        assert!(calls_check_crate("fn f<'a>(x: &'a str) { check_crate!() }"));
    }
}
