//! Проза вердикта внешней калитки для хука pre-commit: из машинной строки
//! JSON — человекочитаемая строка GATE, и отказ печатается отказом (работа
//! w-hook-verdict-prose).

use crate::gate::counts_from_json;
use crate::gate::Verdict;

/// Строка `fix:` для отказа калитки по строке прозы `GATE FAIL: …`: пусто для
/// успеха и для шага без механического исправления.
pub(crate) fn fix_line(prose: &str) -> Option<String> {
    let (step, code) = crate::cause::gate_fail(prose)?;
    crate::render::fix_line(code?, &step)
}

/// Человекочитаемый вердикт из JSON-вердикта внешней калитки: проза для
/// терминала и доказательства, структура уходит отдельно. Успех читается обратно
/// в `Verdict` и печатается его `text()`, как у прямого `cargo dacc gate`:
/// второго сборщика строки нет (работа w-hook-verdict-tests).
pub(crate) fn prose_from_json(json: &str) -> String {
    // Отказ печатается отказом (работа w-hook-verdict-prose): шаг и код из JSON, в
    // той же форме, что у `Fail::text`.
    if json.starts_with("{\"ok\":false") {
        let text = |key: &str| json_string(json, key).unwrap_or_else(|| "?".to_owned());
        return format!("GATE FAIL: {} [{}]", text("step"), text("code"));
    }
    // Часть, которую не прочесть (калитка другой версии), не прячет счёт; строка
    // без счёта не отказ: вердикт без числа.
    match (Verdict::from_json(json), counts_from_json(json)) {
        (Some(verdict), _) => verdict.text(),
        (None, Some((passed, total))) => format!("GATE OK ({passed} of {total})"),
        (None, None) => "GATE OK".to_owned(),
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
    use crate::gate::{TestsCount, TestsProfile, Verdict};

    /// Вердикт без частей: тест называет только то, что ему нужно.
    fn bare() -> Verdict {
        Verdict {
            passed: 16,
            total: 16,
            skipped: vec![],
            attacks: None,
            msrv: None,
            msrv_attacks: None,
            journal_only: false,
            records_tier: None,
            extra: None,
            nightly: None,
            tests_profile: None,
            tests_count: None,
        }
    }

    fn profile() -> TestsProfile {
        TestsProfile {
            name: "fast".to_owned(),
            skipped_tests: 3,
            skipped_binaries: 20,
        }
    }

    /// Красный до правки: хук терял из строки `attacks` и `tests` (профиль,
    /// пропущенные тесты и бинари), хотя прямая калитка их печатает.
    #[test]
    fn the_prose_keeps_the_attacks_and_the_tests_profile() {
        let verdict = Verdict {
            attacks: Some(20),
            tests_profile: Some(profile()),
            ..bare()
        };
        assert_eq!(
            prose_from_json(&verdict.json()),
            "GATE OK (16 of 16; attacks 20; tests: profile fast, skipped tests 3, binaries 20)"
        );
    }

    /// Число и пол тестов проходят круг `json` → `from_json` → `text` во всех формах.
    #[test]
    fn the_prose_keeps_the_tests_count_and_the_floor() {
        for (passed, floor, prose) in [
            (Some(1234), Some(1200), "tests passed 1234, floor 1200"),
            (Some(1234), None, "tests passed 1234"),
            (
                None,
                Some(1200),
                "tests floor 1200 not checked (commit test profile, records tier or gate_command)",
            ),
        ] {
            let verdict = Verdict {
                attacks: Some(20),
                tests_count: Some(TestsCount { passed, floor }),
                ..bare()
            };
            assert_eq!(
                prose_from_json(&verdict.json()),
                format!("GATE OK (16 of 16; attacks 20; {prose})")
            );
        }
    }

    #[test]
    fn the_prose_names_the_records_tier_and_the_attacks() {
        assert_eq!(
            prose_from_json("{\"ok\":true,\"passed\":14,\"total\":14,\"tier\":\"records\",\"packages\":[\"reg\"]}"),
            "GATE OK (records tier: 14 of 14; checked: reg)"
        );
        assert_eq!(
            prose_from_json("{\"ok\":true,\"passed\":16,\"total\":16,\"attacks\":20}"),
            "GATE OK (16 of 16; attacks 20)"
        );
    }

    /// Ярус вердикта по номеру: пять ярусов, как их строит калитка.
    fn tier(index: usize, verdict: Verdict) -> (&'static str, Verdict) {
        match index {
            0 => (
                "commit",
                Verdict {
                    attacks: Some(20),
                    ..verdict
                },
            ),
            1 => (
                "commit with msrv",
                Verdict {
                    attacks: Some(20),
                    msrv: Some("1.83.0".to_owned()),
                    msrv_attacks: Some(19),
                    ..verdict
                },
            ),
            2 => (
                "records",
                Verdict {
                    records_tier: Some(vec!["app".to_owned(), "reg".to_owned()]),
                    ..verdict
                },
            ),
            3 => (
                "journal only",
                Verdict {
                    journal_only: true,
                    ..verdict
                },
            ),
            _ => (
                "nightly",
                Verdict {
                    nightly: Some(vec!["cov".to_owned(), "mutants".to_owned()]),
                    ..verdict
                },
            ),
        }
    }

    /// Круг: проза хука равна прозе калитки для каждого сочетания яруса, добавочных
    /// шагов, профиля тестов и невыполненных шагов, и для тех, что калитка не
    /// строит (ночной ярус с профилем тестов, например).
    #[test]
    fn the_prose_of_the_hook_is_the_prose_of_the_gate_for_every_combination() {
        let mut checked = 0;
        for index in 0..5 {
            for extra in [None, Some((1, 2))] {
                for tests_profile in [None, Some(profile())] {
                    for skipped in [
                        vec![],
                        vec!["external names".to_owned(), "markdown links".to_owned()],
                    ] {
                        let base = Verdict {
                            extra,
                            tests_profile: tests_profile.clone(),
                            skipped,
                            ..bare()
                        };
                        let (name, verdict) = tier(index, base);
                        assert_eq!(
                            prose_from_json(&verdict.json()),
                            verdict.text(),
                            "{name}, json {}",
                            verdict.json()
                        );
                        checked += 1;
                    }
                }
            }
        }
        assert_eq!(checked, 40);
    }

    /// Калитка другой версии: часть вердикта не читается, а счёт читается, и хук
    /// печатает счёт, ничего не додумывая нулями.
    #[test]
    fn a_tests_profile_without_its_counts_leaves_the_count() {
        assert_eq!(
            prose_from_json("{\"ok\":true,\"passed\":16,\"total\":16,\"attacks\":20,\"tests_profile\":\"fast\"}"),
            "GATE OK (16 of 16)"
        );
    }

    #[test]
    fn a_records_tier_without_its_packages_leaves_the_count() {
        assert_eq!(
            prose_from_json("{\"ok\":true,\"passed\":14,\"total\":14,\"tier\":\"records\"}"),
            "GATE OK (14 of 14)"
        );
    }

    #[test]
    fn a_nightly_tier_without_its_steps_leaves_the_count() {
        assert_eq!(
            prose_from_json("{\"ok\":true,\"passed\":2,\"total\":2,\"tier\":\"nightly\"}"),
            "GATE OK (2 of 2)"
        );
    }

    #[test]
    fn a_failure_reads_like_the_failure_of_the_gate() {
        assert_eq!(
            prose_from_json("{\"ok\":false,\"code\":\"step-failed\",\"step\":\"cargo \\\"x\\\"\",\"exit_code\":1}"),
            "GATE FAIL: cargo \"x\" [step-failed]"
        );
    }

    #[test]
    fn a_line_that_cannot_be_read_is_a_verdict_without_the_count() {
        assert_eq!(prose_from_json("{\"ok\":true}"), "GATE OK");
    }
}
