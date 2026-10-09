//! Поиск вызова `check_crate!(` в тексте: общий для шага правил калитки и
//! проверки ослабления правил.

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
        } else if c == '"' {
            i = skip_string(&chars, i + 1, 0);
        } else if c == 'r' && is_raw_start(&chars, i) {
            let mut at = i + 1;
            while chars.get(at) == Some(&'#') {
                at += 1;
            }
            i = skip_string(&chars, at + 1, at - i - 1);
        } else if c == '\'' {
            i = skip_char(&chars, i);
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

/// Начало сырой строки: `r"`, `r#"` … и не хвост другого имени.
fn is_raw_start(chars: &[char], at: usize) -> bool {
    if at > 0 && (chars[at - 1].is_alphanumeric() || chars[at - 1] == '_') {
        return false;
    }
    let mut next = at + 1;
    while chars.get(next) == Some(&'#') {
        next += 1;
    }
    chars.get(next) == Some(&'"')
}

/// Индекс за закрывающей кавычкой; `hashes` — число `#` сырой строки (0 — обычная
/// строка с экранированием).
fn skip_string(chars: &[char], mut i: usize, hashes: usize) -> usize {
    while i < chars.len() {
        match chars[i] {
            '\\' if hashes == 0 => i += 2,
            '"' if chars[i + 1..].iter().take(hashes).all(|&c| c == '#')
                && chars.len() - i > hashes =>
            {
                return i + 1 + hashes;
            }
            _ => i += 1,
        }
    }
    chars.len()
}

/// Символьный литерал (`'a'`, `'\n'`) пропускается, время жизни (`'a`) — нет.
fn skip_char(chars: &[char], at: usize) -> usize {
    match (chars.get(at + 1), chars.get(at + 2)) {
        (Some('\\'), _) => {
            let mut i = at + 2;
            while i < chars.len() && chars[i] != '\'' {
                i += 1;
            }
            i + 1
        }
        (Some(_), Some('\'')) => at + 3,
        _ => at + 1,
    }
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
