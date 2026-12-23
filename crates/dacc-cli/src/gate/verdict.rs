//! Вердикт калитки: структурный успех и отказ с кодом причины.

use crate::code::{self, Code};
use crate::format;

/// Отказ калитки: шаг, стабильный код причины и код возврата. Шаги о правилах зовёт ещё
/// `cargo dacc rules`, поэтому тип виден всему крейту.
pub(crate) struct Fail {
    pub(crate) step: String,
    pub(crate) refusal: Code,
    pub(crate) exit_code: u8,
}

impl Fail {
    /// Человекочитаемый вердикт отказа: текст шага и код причины рядом.
    pub(super) fn text(&self) -> String {
        format!("GATE FAIL: {} [{}]", self.step, self.refusal)
    }

    /// Строка `fix:` с исправлением шага: пусто, когда оно не механическое.
    pub(super) fn fix_line(&self) -> Option<String> {
        crate::render::fix_line(self.refusal, &self.step)
    }

    /// Машинный вердикт отказа: код причины, шаг и код возврата полями.
    pub(super) fn json(&self) -> String {
        format!(
            "{{\"ok\":false,\"code\":{},\"step\":{},\"exit_code\":{}}}",
            format::string(self.refusal),
            format::string(&self.step),
            self.exit_code
        )
    }
}

/// Структурный вердикт калитки (решение 22): поля, а не предложение.
pub struct Verdict {
    /// Число пройденных шагов.
    pub passed: usize,
    /// Общее число шагов.
    pub total: usize,
    /// Невыполненные шаги (без предмета проверки).
    pub skipped: Vec<String>,
    /// Полная калитка: число прошедших атак.
    pub attacks: Option<usize>,
    /// Полная калитка: минимальный тулчейн, на котором проверяли.
    pub msrv: Option<String>,
    /// Полная калитка: число прошедших атак на минимальном тулчейне.
    pub msrv_attacks: Option<usize>,
    /// Калитка журнала: дерево без журнала уже проверено.
    pub journal_only: bool,
    /// Ярус записей (ADR-2026-077): пакеты реестра и зависимых, которые он
    /// проверил. У прочих ярусов поля нет, и их вердикт не меняется.
    pub records_tier: Option<Vec<String>>,
    /// Добавочные шаги проекта яруса (ADR-2026-082): пройдено и всего. Счёт
    /// `passed` и `total` — только встроенные шаги; без добавочных шагов поля
    /// нет, и строка вердикта прежняя.
    pub extra: Option<(usize, usize)>,
    /// Ночной прогон: имена пройденных ночных шагов; `passed` и `total` тогда —
    /// их число, встроенных шагов в нём нет.
    pub nightly: Option<Vec<String>>,
    /// Ярус коммита с `commit_test_profile` (ADR-2026-084): профиль nextest и то, что
    /// прогон не запустил. У прочих ярусов и без ключа поля нет.
    pub tests_profile: Option<TestsProfile>,
    /// Число прошедших тестов (с 1.2.0): полный прогон рабочего пространства без профиля
    /// называет число и, если в `dacc.toml` задан `tests_floor`, пол; ярус с профилем и ярус
    /// записей называют только пол и что он не сверен. Без прогона тестов (команда проекта) и
    /// без ключа на этих ярусах поля нет.
    pub tests_count: Option<TestsCount>,
}

/// Число прошедших тестов и пол в вердикте.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestsCount {
    /// Число прошедших тестов из итога nextest; `None` — ярус число не называет (его тесты — часть).
    pub passed: Option<usize>,
    /// Пол из настройки дерева; `None` — ключ не задан.
    pub floor: Option<usize>,
}

/// Профиль яруса коммита и не запущенное им, из журнала шага тестов.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestsProfile {
    /// Имя профиля nextest (`commit_test_profile`).
    pub name: String,
    /// Тесты запущенных бинарей, которые прогон пропустил (`skipped` строки Summary).
    pub skipped_tests: usize,
    /// Бинари, исключённые профилем целиком: их тесты nextest не считает.
    pub skipped_binaries: usize,
}

impl TestsCount {
    /// Часть строки вердикта: число и пол, либо пол и слова «не сверен» (ярус число не называет).
    fn text(&self) -> String {
        match (self.passed, self.floor) {
            (Some(passed), Some(floor)) => format!("; tests passed {passed}, floor {floor}"),
            (Some(passed), None) => format!("; tests passed {passed}"),
            (None, Some(floor)) => format!("; tests floor {floor} not checked (commit test profile, records tier or gate_command)"),
            (None, None) => String::new(),
        }
    }
}

impl Verdict {
    /// Человекочитаемый вердикт: `GATE OK (<n> of <m>; …)`. Когда шаги не
    /// выполнялись, счёт не обещает полного числа шагов — он явно называет
    /// «K not run», чтобы знаменатель не читался как «все шаги проверены».
    pub fn text(&self) -> String {
        let count = if self.skipped.is_empty() {
            format!("{} of {}", self.passed, self.total)
        } else {
            format!(
                "{} of {}, {} not run",
                self.passed,
                self.total,
                self.skipped.len()
            )
        };
        let count = match self.extra {
            Some((passed, total)) => format!("{count}; extra {passed} of {total}"),
            None => count,
        };
        let mut verdict = if let Some(steps) = &self.nightly {
            format!(
                "GATE OK (nightly tier: {count}; steps: {}",
                steps.join(", ")
            )
        } else if let Some(packages) = &self.records_tier {
            format!(
                "GATE OK (records tier: {count}; checked: {}",
                packages.join(", ")
            )
        } else if self.journal_only {
            format!(
                "GATE OK ({count}; journal only — the tree without the journal is already checked"
            )
        } else if let (Some(msrv), Some(msrv_attacks)) = (&self.msrv, &self.msrv_attacks) {
            format!(
                "GATE OK ({count}; attacks {}, on {} — {}",
                self.attacks.unwrap_or(0),
                msrv,
                msrv_attacks
            )
        } else {
            // Ярус коммита (решение 33): атаки есть, MSRV не проверялся.
            format!("GATE OK ({count}; attacks {}", self.attacks.unwrap_or(0))
        };
        if let Some(tests) = &self.tests_profile {
            verdict.push_str(&format!(
                "; tests: profile {}, skipped tests {}, binaries {}",
                tests.name, tests.skipped_tests, tests.skipped_binaries
            ));
        }
        if let Some(tests) = &self.tests_count {
            verdict.push_str(&tests.text());
        }
        if !self.skipped.is_empty() {
            verdict.push_str("; not run: ");
            verdict.push_str(&self.skipped.join(", "));
        }
        verdict.push(')');
        verdict
    }

    /// Машинный вердикт: пройденные и общее число шагов, атаки, тулчейн и
    /// невыполненные шаги полями. `msrv` и `msrv_attacks` есть только у полного
    /// яруса (решение 33): ярус коммита их не несёт, и поля отсутствуют. Ярус
    /// записей называет себя полями `tier` и `packages` и не несёт атак.
    pub fn json(&self) -> String {
        let mut verdict = format!(
            "{{\"ok\":true,\"passed\":{},\"total\":{}",
            self.passed, self.total
        );
        if let Some(steps) = &self.nightly {
            let names: Vec<String> = steps.iter().map(|name| format::string(name)).collect();
            verdict.push_str(&format!(
                ",\"tier\":\"nightly\",\"steps\":[{}]",
                names.join(",")
            ));
        } else if let Some(packages) = &self.records_tier {
            let names: Vec<String> = packages.iter().map(|name| format::string(name)).collect();
            verdict.push_str(&format!(
                ",\"tier\":\"records\",\"packages\":[{}]",
                names.join(",")
            ));
        } else if self.journal_only {
            verdict.push_str(",\"journal_only\":true");
        } else {
            verdict.push_str(&format!(",\"attacks\":{}", self.attacks.unwrap_or(0)));
            if let Some(msrv) = &self.msrv {
                verdict.push_str(&format!(",\"msrv\":{}", format::string(msrv)));
            }
            if let Some(msrv_attacks) = self.msrv_attacks {
                verdict.push_str(&format!(",\"msrv_attacks\":{msrv_attacks}"));
            }
        }
        if let Some(tests) = &self.tests_profile {
            verdict.push_str(&format!(
                ",\"tests_profile\":{},\"tests_skipped\":{},\"binaries_skipped\":{}",
                format::string(&tests.name),
                tests.skipped_tests,
                tests.skipped_binaries
            ));
        }
        if let Some(tests) = &self.tests_count {
            if let Some(passed) = tests.passed {
                verdict.push_str(&format!(",\"tests_passed\":{passed}"));
            }
            if let Some(floor) = tests.floor {
                verdict.push_str(&format!(",\"tests_floor\":{floor}"));
            }
        }
        if let Some((passed, total)) = self.extra {
            verdict.push_str(&format!(
                ",\"extra_passed\":{passed},\"extra_total\":{total}"
            ));
        }
        if !self.skipped.is_empty() {
            verdict.push_str(",\"skipped\":[");
            verdict.push_str(
                &self
                    .skipped
                    .iter()
                    .map(|step| format::string(step))
                    .collect::<Vec<_>>()
                    .join(","),
            );
            verdict.push(']');
        }
        verdict.push('}');
        verdict
    }
}

/// Шаг упал.
pub(super) fn fail(step: impl Into<String>) -> Fail {
    Fail {
        step: step.into(),
        refusal: code::STEP_FAILED,
        exit_code: 1,
    }
}

/// Калитку не из чего или нечем выполнить.
pub(super) fn start_fail(step: impl Into<String>) -> Fail {
    Fail {
        step: step.into(),
        refusal: code::START_ERROR,
        exit_code: 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::{DACC_TOTAL, FULL_TIER_STEPS, JOURNAL_ONLY_TOTAL};

    /// Снимок обеих форм вердикта полной калитки (решение 22): проза для
    /// человека, поля для машины.
    #[test]
    fn verdict_renders_prose_and_json_fields() {
        let verdict = Verdict {
            passed: 11,
            total: DACC_TOTAL,
            skipped: vec!["external names".to_owned(), "markdown links".to_owned()],
            attacks: Some(20),
            msrv: Some("1.83.0".to_owned()),
            msrv_attacks: Some(20),
            journal_only: false,
            records_tier: None,
            extra: None,
            tests_profile: None,
            tests_count: None,
            nightly: None,
        };
        // Число шагов — длина таблицы: новый шаг не ломает снимок формы.
        assert_eq!(
            verdict.text(),
            format!("GATE OK (11 of {DACC_TOTAL}, 2 not run; attacks 20, on 1.83.0 — 20; not run: external names, markdown links)")
        );
        assert_eq!(
            verdict.json(),
            format!("{{\"ok\":true,\"passed\":11,\"total\":{DACC_TOTAL},\"attacks\":20,\"msrv\":\"1.83.0\",\"msrv_attacks\":20,\"skipped\":[\"external names\",\"markdown links\"]}}")
        );
    }

    /// Ярус коммита (решение 33): атаки есть, MSRV не проверялся — проза не
    /// называет тулчейн, JSON не несёт `msrv` и `msrv_attacks`.
    #[test]
    fn commit_tier_verdict_omits_msrv() {
        let verdict = Verdict {
            passed: 8,
            total: DACC_TOTAL - FULL_TIER_STEPS,
            skipped: vec!["external names".to_owned()],
            attacks: Some(20),
            msrv: None,
            msrv_attacks: None,
            journal_only: false,
            records_tier: None,
            extra: None,
            tests_profile: None,
            tests_count: None,
            nightly: None,
        };
        let total = DACC_TOTAL - FULL_TIER_STEPS;
        assert_eq!(
            verdict.text(),
            format!("GATE OK (8 of {total}, 1 not run; attacks 20; not run: external names)")
        );
        assert_eq!(
            verdict.json(),
            format!("{{\"ok\":true,\"passed\":8,\"total\":{total},\"attacks\":20,\"skipped\":[\"external names\"]}}")
        );
    }

    /// Калитка журнала не считает атаки и не называет тулчейн: JSON несёт
    /// признак `journal_only`, а не пустые поля.
    #[test]
    fn journal_only_verdict_omits_attacks_and_msrv() {
        let verdict = Verdict {
            passed: 3,
            total: JOURNAL_ONLY_TOTAL,
            skipped: vec![],
            attacks: None,
            msrv: None,
            msrv_attacks: None,
            journal_only: true,
            records_tier: None,
            extra: None,
            tests_profile: None,
            tests_count: None,
            nightly: None,
        };
        assert_eq!(
            verdict.text(),
            "GATE OK (3 of 4; journal only — the tree without the journal is already checked)"
        );
        assert_eq!(
            verdict.json(),
            "{\"ok\":true,\"passed\":3,\"total\":4,\"journal_only\":true}"
        );
    }
    /// Ярус записей называет себя и пакеты, не несёт атак и тулчейна; его
    /// невыполненные шаги названы так же, как у остальных ярусов.
    #[test]
    fn records_tier_verdict_names_the_tier_and_the_packages() {
        let verdict = Verdict {
            passed: 13,
            total: 14,
            skipped: vec!["external names".to_owned()],
            attacks: None,
            msrv: None,
            msrv_attacks: None,
            journal_only: false,
            records_tier: Some(vec!["app".to_owned(), "reg".to_owned()]),
            extra: None,
            tests_profile: None,
            tests_count: None,
            nightly: None,
        };
        assert_eq!(
            verdict.text(),
            "GATE OK (records tier: 13 of 14, 1 not run; checked: app, reg; not run: external names)"
        );
        assert_eq!(
            verdict.json(),
            "{\"ok\":true,\"passed\":13,\"total\":14,\"tier\":\"records\",\"packages\":[\"app\",\"reg\"],\"skipped\":[\"external names\"]}"
        );
        let whole = Verdict {
            passed: 14,
            skipped: vec![],
            ..verdict
        };
        assert_eq!(
            whole.text(),
            "GATE OK (records tier: 14 of 14; checked: app, reg)"
        );
    }

    /// Добавочные шаги называются отдельно в той же строке и полями
    /// `extra_passed`, `extra_total` в JSON; встроенный счёт не меняется. Без них
    /// строка и JSON прежние.
    #[test]
    fn extra_steps_are_named_beside_the_builtin_count() {
        let verdict = Verdict {
            passed: 16,
            total: 16,
            skipped: vec![],
            attacks: Some(20),
            msrv: None,
            msrv_attacks: None,
            journal_only: false,
            records_tier: None,
            extra: Some((1, 1)),
            tests_profile: None,
            tests_count: None,
            nightly: None,
        };
        assert_eq!(
            verdict.text(),
            "GATE OK (16 of 16; extra 1 of 1; attacks 20)"
        );
        let plain = Verdict {
            extra: None,
            ..verdict
        };
        assert_eq!(plain.text(), "GATE OK (16 of 16; attacks 20)");
        assert_eq!(
            plain.json(),
            "{\"ok\":true,\"passed\":16,\"total\":16,\"attacks\":20}"
        );
        let tiered = Verdict {
            tests_profile: Some(TestsProfile {
                name: "fast".to_owned(),
                skipped_tests: 3,
                skipped_binaries: 20,
            }),
            ..plain
        };
        assert_eq!(
            tiered.text(),
            "GATE OK (16 of 16; attacks 20; tests: profile fast, skipped tests 3, binaries 20)"
        );
        assert_eq!(
            tiered.json(),
            "{\"ok\":true,\"passed\":16,\"total\":16,\"attacks\":20,\"tests_profile\":\"fast\",\"tests_skipped\":3,\"binaries_skipped\":20}"
        );
    }

    /// Число тестов (с 1.2.0): с полом — число и пол; без ключа — одно число; ярус без числа — пол
    /// и слова «не сверен»; без прогона тестов поля нет, и вердикт прежний.
    #[test]
    fn the_tests_count_names_the_number_and_the_floor_or_that_it_was_not_checked() {
        let with = |tests_count| Verdict {
            passed: 16,
            total: 16,
            skipped: vec![],
            attacks: Some(20),
            msrv: None,
            msrv_attacks: None,
            journal_only: false,
            records_tier: None,
            extra: None,
            tests_profile: None,
            tests_count,
            nightly: None,
        };
        let count = |passed, floor| with(Some(TestsCount { passed, floor }));
        assert_eq!(with(None).text(), "GATE OK (16 of 16; attacks 20)");
        for (verdict, prose, json) in [
            (
                count(Some(1234), Some(1200)),
                "tests passed 1234, floor 1200",
                ",\"tests_passed\":1234,\"tests_floor\":1200",
            ),
            (
                count(Some(1234), None),
                "tests passed 1234",
                ",\"tests_passed\":1234",
            ),
            (
                count(None, Some(1200)),
                "tests floor 1200 not checked (commit test profile, records tier or gate_command)",
                ",\"tests_floor\":1200",
            ),
        ] {
            assert_eq!(
                verdict.text(),
                format!("GATE OK (16 of 16; attacks 20; {prose})")
            );
            assert_eq!(
                verdict.json(),
                format!("{{\"ok\":true,\"passed\":16,\"total\":16,\"attacks\":20{json}}}")
            );
        }
    }

    /// Ночной прогон называет ярус и шаги; встроенных шагов и атак в нём нет.
    #[test]
    fn the_nightly_verdict_names_the_tier_and_the_steps() {
        let verdict = Verdict {
            passed: 2,
            total: 2,
            skipped: vec![],
            attacks: None,
            msrv: None,
            msrv_attacks: None,
            journal_only: false,
            records_tier: None,
            extra: None,
            tests_profile: None,
            tests_count: None,
            nightly: Some(vec!["cov".to_owned(), "mutants".to_owned()]),
        };
        assert_eq!(
            verdict.text(),
            "GATE OK (nightly tier: 2 of 2; steps: cov, mutants)"
        );
        assert_eq!(
            verdict.json(),
            "{\"ok\":true,\"passed\":2,\"total\":2,\"tier\":\"nightly\",\"steps\":[\"cov\",\"mutants\"]}"
        );
    }

    /// Отказ калитки: шаг и код возврата полями, рядом — стабильный код причины.
    #[test]
    fn fail_renders_step_and_code() {
        let fail = Fail {
            step: "cargo clippy -D warnings".to_owned(),
            refusal: code::STEP_FAILED,
            exit_code: 1,
        };
        assert_eq!(
            fail.text(),
            "GATE FAIL: cargo clippy -D warnings [step-failed]"
        );
        assert_eq!(
            fail.json(),
            "{\"ok\":false,\"code\":\"step-failed\",\"step\":\"cargo clippy -D warnings\",\"exit_code\":1}"
        );
    }
}
