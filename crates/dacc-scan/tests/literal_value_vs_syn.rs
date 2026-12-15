//! Значение строки в шаблоне (решение 70, работа w-pattern-string-literal) против настоящего
//! разбора литерала: на тысячах случайных строк, обычных и сырых, с экранировками, переводами строк
//! и неверными последовательностями, шаблон из значений, которые даёт `syn::LitStr::value`, находит
//! ровно те литералы файла, которые `syn` принимает, и ни одного из тех, которые отвергает.
//!
//! Проверка идёт через открытый API (`check_member`), без доступа к лексеру: файл с `N` константами,
//! правило с вариантами `"значение"`, известный долг, равный числу принятых `syn` литералов. Равенство
//! и ошибка при долге на единицу меньше и больше держат оба направления: найден не меньше (иначе
//! долг устарел) и не больше (иначе превышен). Второе правило ловит принятый зря: его варианты —
//! `"c"*` для каждого символа, с которого может начаться значение (весь ASCII, `U+0080..U+00FF`,
//! не-ASCII кусков, знак замены и последний скаляр), и счёт тех же литералов должен быть равен числу принятых `syn`
//! непустых значений: литерал, который `syn` отвергает, а мы читаем, добавил бы лишнее. Границы: `syn` разбирает литерал разбором
//! `proc-macro2`, а не компилятором, и не нормализует `\r\n` в сырой строке, поэтому для сырых строк
//! ожидаемое значение нормализуется (компилятор нормализует исходник целиком).
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::as_conversions, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::cast_possible_truncation,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::integer_division, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 2 места на 2026-12-15"
)]
#![expect(clippy::range_plus_one, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::too_many_lines, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 2 места на 2026-12-15")]

use dacc_rules::{check_member, AllowEntry, MeasureBuf, Rule};
use std::fs;
use std::path::Path;

struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Куски тела литерала: буквы, пробелы, не-ASCII, все экранировки языка, их неверные формы, переводы
/// строк (в том числе `\r\n` и одинокий `\r`) и продолжение строки.
const FRAGMENTS: &[&str] = &[
    "a",
    "b",
    "Z",
    " ",
    "é",
    "日",
    "\u{1F600}",
    "\\n",
    "\\r",
    "\\t",
    "\\\\",
    "\\\"",
    "\\'",
    "\\0",
    "\\x41",
    "\\x7f",
    "\\x80",
    "\\xff",
    "\\x4",
    "\\xg1",
    "\\u{41}",
    "\\u{4_1}",
    "\\u{_41}",
    "\\u{41_}",
    "\\u{}",
    "\\u{D800}",
    "\\u{10FFFF}",
    "\\u{110000}",
    "\\u{1234567}",
    "\\u41",
    "\\q",
    "\\\n",
    "\\\n   ",
    "\\\r\n\t",
    "\n",
    "\r\n",
    "\r",
    "\\ ",
    "\\é",
    "\\1",
    "'",
    "#",
    "\\u{7F}",
    "\\u{0}",
    "|",
    ",",
    ";",
];

/// Значение как текст атома: всё, кроме букв и цифр ASCII и пробела, — через `\u{…}`.
fn atom_text(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        if c.is_ascii_alphanumeric() || c == ' ' {
            out.push(c);
        } else {
            out.push_str(&format!("\\u{{{:x}}}", u32::from(c)));
        }
    }
    out.push('"');
    out
}

#[test]
fn string_values_in_a_pattern_agree_with_the_literal_parser() {
    let mut rng = Rng(0x2545_F491_4F6C_DD1D);
    let (mut source, mut atoms, mut valid, mut total) = (String::new(), Vec::new(), 0usize, 0usize);
    let mut non_empty = 0usize;
    for index in 0..2_000 {
        let body: String = (0..1 + rng.below(6))
            .map(|_| FRAGMENTS[rng.below(FRAGMENTS.len())])
            .collect();
        let raw = index % 3 == 0;
        // Сырая строка с кавычкой внутри кончилась бы раньше времени и сломала весь файл.
        if raw && body.contains('"') {
            continue;
        }
        let hashes = if raw {
            "#".repeat(rng.below(3))
        } else {
            String::new()
        };
        let literal = if raw {
            format!("r{hashes}\"{body}\"{hashes}")
        } else {
            format!("\"{body}\"")
        };
        total += 1;
        source.push_str(&format!("pub const C{index}: &str = {literal};\n"));
        if let Ok(parsed) = syn::parse_str::<syn::LitStr>(&literal) {
            let value = parsed.value();
            let value = if raw {
                value.replace("\r\n", "\n")
            } else {
                value
            };
            let atom = atom_text(&value);
            if !atoms.contains(&atom) {
                atoms.push(atom);
            }
            valid += 1;
            non_empty += usize::from(!value.is_empty());
        }
    }
    assert!(
        valid > total / 4 && valid < total - total / 4,
        "{valid} of {total}"
    );
    assert!(atoms.len() > 200, "distinct values: {}", atoms.len());

    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-scan-literal-vs-syn")
        .join(std::process::id().to_string());
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src")).expect("the fixture directory");
    fs::write(dir.join("src/lib.rs"), "//! Literals.\n").expect("lib.rs");
    fs::write(dir.join("src/lits.rs"), &source).expect("lits.rs");

    let rule = Rule::new(
        "r-values",
        MeasureBuf::ForbiddenPattern {
            pattern: atoms.join(" | "),
            scope: vec!["src/lits.rs".to_owned()],
            production_only: false,
        },
    );
    let debt = |count: usize| {
        vec![AllowEntry {
            rule: "r-values".to_owned(),
            path: "src/lits.rs".to_owned(),
            measure: count,
            discharge: "w-values".to_owned(),
        }]
    };
    let judge = |count: usize| {
        check_member(
            Some("fixture"),
            &dir,
            Path::new("src/lib.rs"),
            std::slice::from_ref(&rule),
            &debt(count),
        )
        .errors
    };
    // Найдено ровно столько литералов, сколько принял `syn`: ни пропущенных, ни лишних.
    assert!(judge(valid).is_empty(), "{:?}", judge(valid));
    // Контроль, что равенство не случайно: долг на единицу меньше или больше — ошибка.
    assert_eq!(judge(valid - 1).len(), 1);
    assert_eq!(judge(valid + 1).len(), 1);

    // Принятое зря: любой литерал с непустым значением, у которого значение начинается с символа из
    // набора, ловится префиксным атомом; таких должно быть ровно столько, сколько принял `syn`.
    let starters: Vec<String> = ('\u{0}'..='\u{ff}')
        .chain(['日', '\u{1F600}', '\u{FFFD}', '\u{10FFFF}'])
        .map(|c| format!("{}*", atom_text(&c.to_string())))
        .collect();
    let starts = Rule::new(
        "r-starts",
        MeasureBuf::ForbiddenPattern {
            pattern: starters.join(" | "),
            scope: vec!["src/lits.rs".to_owned()],
            production_only: false,
        },
    );
    let debt = |count: usize| {
        vec![AllowEntry {
            rule: "r-starts".to_owned(),
            path: "src/lits.rs".to_owned(),
            measure: count,
            discharge: "w-values".to_owned(),
        }]
    };
    let judge = |count: usize| {
        check_member(
            Some("fixture"),
            &dir,
            Path::new("src/lib.rs"),
            std::slice::from_ref(&starts),
            &debt(count),
        )
        .errors
    };
    assert!(judge(non_empty).is_empty(), "{:?}", judge(non_empty));
    assert_eq!(judge(non_empty - 1).len(), 1);
    assert_eq!(judge(non_empty + 1).len(), 1);
    let _ = fs::remove_dir_all(&dir);
}
