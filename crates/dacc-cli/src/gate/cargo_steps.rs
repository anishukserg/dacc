//! Шаги cargo, общие для яруса коммита и яруса записей: форматирование, clippy,
//! тесты через nextest и документация. Ярус коммита исполняет их по всему
//! рабочему пространству, ярус записей (ADR-2026-077) — по пакетам реестра и
//! крейтов, зависящих от него; командная строка шага от охвата зависит только
//! этим местом (`--workspace` или пары `-p <пакет>`), остальное одно.

use super::floor::check_count;
use super::harness;
use super::runner::{show_failure, without_nextest_env};
use super::{fail, Fail, Gate, TestsCount, TestsProfile};
use std::ffi::{OsStr, OsString};
use std::path::Path;

/// Шаги, запускающие rustc, получают структурные диагностики (решение 71,
/// w-gate-diag): отказ шага показывает digest ридера, а не окно строк. Шаги
/// атак и пробы кодов остаются текстовыми — их журналы считает калитка.
pub(super) const JSON: &str = "--message-format=json";

/// Программа, без которой шаг тестов не запускается (решение 74): отказ без
/// отката на `cargo test`, чтобы одно дерево давало один вердикт.
pub(super) const NEXTEST: &str = "cargo-nextest";

/// Аргументы `cargo nextest run` после манифеста и охвата (решение 74,
/// w-gate-nextest). Каждый закрепляет вердикт против настройки дерева
/// (`.config/nextest.toml` принадлежит проекту, и её сроки и группы действуют, а
/// вердикт не меняется): `--all-targets` — все цели; `--no-fail-fast` — прогон
/// не останавливается на первом провале, как и у `cargo test --no-fail-fast`;
/// `--retries 0` — повтор превратил бы падающий тест в FLAKY и проход;
/// `--ignore-default-filter` — `default-filter` профиля молча выкинул бы тесты (кроме яруса
/// коммита с `commit_test_profile`, ADR-2026-084: там фильтр профиля и есть выбор тестов, и
/// флаг не передаётся, а передаётся `--profile <имя>`);
/// `--no-tests=pass` — дерево без тестов проходит, как у `cargo test`;
/// `--status-level fail` и `--failure-output immediate` — журнал остаётся
/// договором с digest: при `status-level = "none"` или `failure-output =
/// "never"` упавший тест назван без места паники; `--success-output=never` — вывод прошедшего теста в
/// журнал не попадает: при `success-output = "final"` с `final-status-level = "all"` вывод
/// прошедшего теста идёт после итога прогона, и строки, похожие на `Starting` и `Summary`, открывают
/// в разборе второй прогон и раздувают число прошедших, с которым калитка сверяет `tests_floor`
/// (при `immediate` вывод ложится внутрь прогона, до строки `Summary`, и число не растёт). Профиль закреплён не флагом, а
/// очисткой окружения (`without_nextest_env`). `--cargo-message-format=json` —
/// у nextest `--message-format` значит формат результатов тестов.
pub(super) const NEXTEST_FLAGS: [&str; 10] = [
    "--all-targets",
    "--no-fail-fast",
    "--locked",
    "--cargo-message-format=json",
    "--no-tests=pass",
    "--retries=0",
    "--ignore-default-filter",
    "--status-level=fail",
    "--failure-output=immediate",
    "--success-output=never",
];

/// Аргументы `cargo nextest run`: подкоманда, манифест, охват и флаги шага. Одно место на локальный
/// прогон и прогон на тестовой машине: слова — те же, различается только путь манифеста.
/// С `profile` (ярус коммита с ключом) уходят `--profile <имя>` и все флаги, кроме
/// `--ignore-default-filter`; без него — прежние слова.
pub(super) fn nextest_args(
    manifest: &OsStr,
    scope: &Scope<'_>,
    profile: Option<&str>,
) -> Vec<OsString> {
    let mut args: Vec<OsString> = ["nextest", "run", "--manifest-path"]
        .into_iter()
        .map(OsString::from)
        .collect();
    args.push(manifest.to_owned());
    args.extend(scope.args().into_iter().map(OsString::from));
    let keep = |flag: &&str| profile.is_none() || *flag != IGNORE_DEFAULT_FILTER;
    args.extend(
        NEXTEST_FLAGS
            .iter()
            .copied()
            .filter(keep)
            .map(OsString::from),
    );
    if let Some(name) = profile {
        args.extend(["--profile", name].map(OsString::from));
    }
    args
}

/// Флаг, снимающий `default-filter` профиля; ярус коммита с профилем его не передаёт.
const IGNORE_DEFAULT_FILTER: &str = "--ignore-default-filter";

/// Охват шага cargo.
pub(super) enum Scope<'a> {
    /// Всё рабочее пространство: ярус коммита.
    Workspace,
    /// Названные пакеты: ярус записей.
    Packages(&'a [String]),
}

impl Scope<'_> {
    /// Аргументы охвата в командной строке cargo.
    pub(super) fn args(&self) -> Vec<&str> {
        match self {
            Scope::Workspace => vec!["--workspace"],
            Scope::Packages(names) => names
                .iter()
                .flat_map(|name| ["-p", name.as_str()])
                .collect(),
        }
    }

    /// Подпись шага в отказе: ярус записей называет пакеты, ярус коммита
    /// остаётся с прежним текстом.
    fn label(&self, step: &str) -> String {
        match self {
            Scope::Workspace => step.to_owned(),
            Scope::Packages(_) => format!("{step} {}", self.args().join(" ")),
        }
    }
}

/// Что шаг тестов добавляет к вердикту: профиль яруса коммита и число тестов с полом.
pub(super) struct TestsOutcome {
    pub(super) profile: Option<TestsProfile>,
    pub(super) count: Option<TestsCount>,
}

impl Gate {
    /// Форматирование: `cargo fmt --check` по всему рабочему пространству; шаг
    /// дешёвый и у обоих ярусов один.
    pub(super) fn fmt_step(&mut self, manifest: &Path) -> Result<(), Fail> {
        let mut fmt = self.cargo(&self.target);
        fmt.args(["fmt", "--manifest-path"])
            .arg(manifest)
            .args(["--all", "--check"]);
        self.cargo_step("cargo fmt --check", "fmt", &mut fmt)?;
        Ok(())
    }

    /// clippy без предупреждений на всех целях охвата.
    pub(super) fn clippy_step(&mut self, manifest: &Path, scope: &Scope<'_>) -> Result<(), Fail> {
        let mut clippy = self.cargo(&self.target);
        clippy
            .args(["clippy", "--manifest-path"])
            .arg(manifest)
            .args(scope.args())
            .args(["--all-targets", "--locked", JSON, "--", "-D", "warnings"]);
        let label = scope.label("cargo clippy -D warnings");
        self.cargo_step(&label, "clippy", &mut clippy)?;
        Ok(())
    }

    /// Тесты идут через cargo nextest (решение 74): цели охвата, без остановки
    /// на первом провале, с закреплённым Cargo.lock. Доктест-атаки выполняются
    /// отдельным шагом под RUSTC_BOOTSTRAP: nextest доктестов не запускает.
    /// Окружение очищено от переменных nextest: вложенный прогон (калитка в
    /// тесте под nextest) унаследовал бы чужой профиль.
    ///
    /// Ярус коммита с `commit_test_profile` (ADR-2026-084) гоняет тесты профиля и возвращает
    /// профиль и не запущенное им (`nextest_skips`); посадка,
    /// `--full`, ярус записей и дерево без ключа гоняют все тесты и профиля не возвращают.
    ///
    /// Пол `tests_floor` (работа w-gate-tests-floor) сверяется с числом прошедших тестов из итога
    /// nextest только на полном прогоне рабочего пространства без профиля: с профилем и по пакетам
    /// реестра тестов меньше, и число не мерило. Вердикт называет число прошедших тестов и пол — или то, что
    /// пол этим ярусом не сверен.
    pub(super) fn tests_step(
        &mut self,
        manifest: &Path,
        scope: &Scope<'_>,
    ) -> Result<TestsOutcome, Fail> {
        let label = scope.label("cargo nextest run --all-targets");
        // Цель `harness = false`, не названная в ключе, отказывает до запуска: молчащую на `--list`
        // цель nextest не запустил бы, а шаг остался бы зелёным (w-nextest-harness-silent). Сверка
        // общая для местного и удалённого прогона; команда проекта шаг тестов не исполняет вовсе.
        harness::check(&self.tree, &self.config.harness_false_targets)
            .map_err(|text| fail(format!("{label} ({text})")))?;
        let profile = self.tier_profile(scope);
        // Шаг идёт на назначенной тестовой машине, если клон её назначил (решение 85,
        // работа w-remote-tests); без назначения или с недоступной машиной — здесь.
        let log =
            if let Some(log) = self.remote_tests(manifest, scope, profile.as_deref(), &label)? {
                log
            } else {
                let mut test = self.cargo(&self.target);
                without_nextest_env(&mut test);
                test.args(nextest_args(
                    manifest.as_os_str(),
                    scope,
                    profile.as_deref(),
                ));
                self.cargo_step(&label, "test", &mut test)?
            };
        // Код выхода шага о прогоне ничего не говорит: псевдоним `nextest` в
        // `.cargo/config.toml` дерева заменяет внешнюю подкоманду другой
        // командой, и та выходит с нулём, не запустив ни одного теста.
        // Свидетельство прогона — строка итога nextest в журнале шага, число из
        // журнала, как у атак; `0 tests run` свидетельство: дерево без тестов
        // проходит. Раннер дерева, не запускающий тесты, даёт число ниже пола;
        // дерево, что печатает итог своей программой, этим не ловится
        // (l-cargo-config-residual).
        let Some(passed) = crate::access::nextest_passed(&log) else {
            show_failure("test", &log);
            return Err(fail(format!(
                "{label} (the log has no nextest summary, so the tests did not run; an alias nextest in .cargo/config.toml of the tree can replace the subcommand)"
            )));
        };
        let floor = self.config.tests_floor;
        let count = if matches!(scope, Scope::Workspace) && profile.is_none() {
            if let Some(floor) = floor {
                check_count("tests", passed, floor, None, "").map_err(|text| {
                    fail(format!(
                        "{label} ({text}; a runner or an alias in .cargo/config.toml of the tree can replace the run)"
                    ))
                })?;
            }
            Some(TestsCount {
                passed: Some(passed),
                floor,
            })
        } else {
            floor.map(|floor| TestsCount {
                passed: None,
                floor: Some(floor),
            })
        };
        let profile = profile.map(|name| {
            let skips = crate::access::nextest_skips(&log);
            TestsProfile {
                name,
                skipped_tests: skips.map_or(0, |skips| skips.tests),
                skipped_binaries: skips.map_or(0, |skips| skips.binaries),
            }
        });
        Ok(TestsOutcome { profile, count })
    }

    /// Профиль яруса коммита: ключ `commit_test_profile` действует только на ярусе коммита —
    /// охват рабочего пространства, не `--full`, без команды проекта.
    fn tier_profile(&self, scope: &Scope<'_>) -> Option<String> {
        let tier =
            matches!(scope, Scope::Workspace) && !self.full && self.config.gate_command.is_none();
        tier.then(|| self.config.commit_test_profile.clone())
            .flatten()
    }

    /// Документация без предупреждений и битых внутренних ссылок.
    pub(super) fn doc_step(&mut self, manifest: &Path, scope: &Scope<'_>) -> Result<(), Fail> {
        let mut doc = self.cargo(&self.target);
        doc.env("RUSTDOCFLAGS", "-D warnings")
            .args(["doc", "--manifest-path"])
            .arg(manifest)
            .args(scope.args())
            .args(["--no-deps", "--locked", JSON]);
        let label = scope.label("cargo doc -D warnings");
        self.cargo_step(&label, "doc", &mut doc)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_workspace_scope_keeps_the_old_command_line_and_label() {
        assert_eq!(Scope::Workspace.args(), ["--workspace"]);
        assert_eq!(
            Scope::Workspace.label("cargo clippy -D warnings"),
            "cargo clippy -D warnings"
        );
    }

    #[test]
    fn the_nextest_arguments_carry_the_manifest_the_scope_and_the_pinned_flags() {
        let args = nextest_args(OsStr::new("/t/Cargo.toml"), &Scope::Workspace, None);
        let words: Vec<_> = args.iter().map(|word| word.to_string_lossy()).collect();
        assert_eq!(
            words[..5],
            [
                "nextest",
                "run",
                "--manifest-path",
                "/t/Cargo.toml",
                "--workspace"
            ]
        );
        assert_eq!(words[5..], NEXTEST_FLAGS);
    }

    #[test]
    fn a_profile_replaces_the_filter_override_and_names_itself() {
        let args = nextest_args(OsStr::new("/t/Cargo.toml"), &Scope::Workspace, Some("fast"));
        let words: Vec<_> = args.iter().map(|word| word.to_string_lossy()).collect();
        assert!(!words.iter().any(|word| word == IGNORE_DEFAULT_FILTER));
        assert_eq!(words[words.len() - 2..], ["--profile", "fast"]);
        let others = NEXTEST_FLAGS
            .iter()
            .filter(|f| **f != IGNORE_DEFAULT_FILTER);
        assert_eq!(
            words[5..words.len() - 2],
            others.copied().collect::<Vec<_>>()
        );
    }

    #[test]
    fn the_package_scope_names_every_package() {
        let names = ["app".to_owned(), "reg".to_owned()];
        let scope = Scope::Packages(&names);
        assert_eq!(scope.args(), ["-p", "app", "-p", "reg"]);
        assert_eq!(
            scope.label("cargo doc -D warnings"),
            "cargo doc -D warnings -p app -p reg"
        );
    }
}
