//! Последовательность шагов калитки: порядок шагов, итоговое число и
//! вердикт.

use super::cargo_steps::{Scope, JSON, NEXTEST};
use super::runner::{installed, no_color, tree_command};
use super::{
    attacks, fail, start_fail, Fail, Gate, TestsCount, Verdict, DACC_TOTAL, DELEGATED_STEPS,
    FULL_TIER_STEPS, JOURNAL_ONLY_TOTAL,
};
use crate::config::Config;
use crate::layout;
use std::fs;
use std::path::Path;

/// Общее число шагов калитки: команда проекта заменяет шесть стандартных шагов
/// cargo и добавляет себя. Число в вердикте обязано быть правдой. Ярус коммита
/// не исполняет полный ярус, и его шаги вычитаются.
fn total(config: &Config, full: bool) -> usize {
    let base = if config.gate_command.is_some() {
        DACC_TOTAL - DELEGATED_STEPS + 1
    } else {
        DACC_TOTAL
    };
    if full {
        base
    } else if config.gate_command.is_some() {
        // В делегированном случае сборка MSRV и зависимости заменены командой
        // проекта; из полного яруса остаётся только атака на минимальной версии.
        base - 1
    } else {
        base - FULL_TIER_STEPS
    }
}

impl Gate {
    pub(super) fn check(mut self) -> Result<Verdict, Fail> {
        if self.nightly {
            return self.check_nightly();
        }
        self.external_names()?;
        self.markdown_links()?;
        self.journal()?;
        if self.journal_only {
            return self.check_journal_build();
        }
        self.directives()?;
        self.workspace()?;
        self.rules_projections()?;
        self.rules()?;
        self.changelog()?;
        self.intake_ttl()?;
        self.levels()?;
        // Ярус записей (ADR-2026-077): шаги формы позади, дальше сборка реестра и
        // его зависимых; всё, чего калитка не может исполнить, остаётся ярусом
        // коммита.
        if self.records {
            if let Some(packages) = self.records_packages() {
                return self.records_steps(packages);
            }
        }
        // Добавочные шаги яруса и их закреплённые версии: отказ версии не ждёт
        // долгих шагов (ADR-2026-082). Сами шаги — после встроенных.
        let extra = self.extra_selected();
        self.extra_versions(&extra)?;
        // Команда проекта — до шагов cargo и вместо шести из них (решение 28).
        let delegated = self.config.gate_command.is_some();
        self.project_command()?;

        // Дальше запускается cargo. Без манифеста в самом дереве cargo пошёл бы
        // искать рабочее пространство в родительских каталогах и собрал бы
        // чужой проект, поэтому манифест обязателен и передаётся явно.
        let manifest = self.tree.join(layout::MANIFEST);
        if !manifest.is_file() {
            return Err(start_fail(
                "no Cargo.toml in the tree — the build does not start",
            ));
        }
        let target = self.target.clone();

        // Инструмент шага тестов проверяется до долгих шагов: отказ не должен
        // ждать clippy. Образец — cargo-deny (решение 13): отказ запуска, без
        // отката на cargo test (решение 74).
        if !delegated && !installed(NEXTEST) {
            return Err(start_fail(
                "cargo-nextest is not installed — cargo install --locked cargo-nextest",
            ));
        }

        // Настройка тестовой машины клона (решение 85) проверяется до долгих шагов.
        if !delegated {
            self.remote_settings()?;
        }

        // Форматирование, clippy и тесты (решения 28, 71, 74) — общие шаги
        // обоих ярусов (`cargo_steps`); команда проекта заменяет их.
        let mut tests_profile = None;
        // Команда проекта заменяет шаг тестов: число не из чего взять, и заданный пол вердикт называет
        // несверенным, а не молчит о нём.
        let mut tests_count = self.config.tests_floor.map(|floor| TestsCount {
            passed: None,
            floor: Some(floor),
        });
        if !delegated {
            self.fmt_step(&manifest)?;
            self.clippy_step(&manifest, &Scope::Workspace)?;
            let tests = self.tests_step(&manifest, &Scope::Workspace)?;
            tests_profile = tests.profile;
            tests_count = tests.count;
        }

        // rustdoc сверяет коды compile_fail только в nightly-режиме; на stable его
        // включает RUSTC_BOOTSTRAP=1 (решение 12). Без сверки атака прошла бы на
        // любой ошибке компиляции, поэтому механизм проверяется до атак.
        self.write_probe()?;
        self.probe_codes("probe", &target.join("probe-build"), None)?;
        self.passed += 1;

        // Отдельный каталог сборки: build.rs зависимостей следят за
        // RUSTC_BOOTSTRAP, и общий кэш пересобирался бы на каждом шаге.
        let mut attacks = self.cargo(&self.build_dir("attacks"));
        attacks
            .env("RUSTC_BOOTSTRAP", "1")
            .args(["test", "--manifest-path"])
            .arg(&manifest)
            .args(["--workspace", "--doc", "--no-fail-fast", "--locked"]);
        let log = self.cargo_step("attacks: cargo test --doc", "attacks", &mut attacks)?;
        // Пол — из настройки проверяемого дерева: число атак у каждого проекта
        // своё, и зашитое число DACC отказывало бы в чужом всегда
        // (решение 20).
        let attacks = attacks::count_attacks(&log, "")?;
        attacks::check_floor(&self.config, attacks, "")?;

        if !delegated {
            self.doc_step(&manifest, &Scope::Workspace)?;
        }

        // Полный ярус (решение 33): MSRV и зависимости — только при приземлении
        // работы. Ярус коммита их пропускает, и вердикт остаётся без msrv.
        let (msrv, msrv_attacks) = if self.full {
            let (msrv, msrv_attacks) = self.full_tier(&manifest, delegated)?;
            (Some(msrv), Some(msrv_attacks))
        } else {
            (None, None)
        };

        // Добавочные шаги проекта — после встроенных, и при команде проекта тоже.
        let extra_passed = self.extra_run(&extra)?;

        Ok(Verdict {
            passed: self.passed,
            total: total(&self.config, self.full),
            skipped: self.skipped.into_iter().map(str::to_owned).collect(),
            attacks: Some(attacks),
            msrv,
            msrv_attacks,
            journal_only: false,
            records_tier: None,
            extra: (!extra.is_empty()).then_some((extra_passed, extra.len())),
            tests_profile,
            tests_count,
            nightly: None,
        })
    }

    /// Полный ярус (решение 33): MSRV и зависимости. Возвращает минимальную
    /// версию Rust дерева и число атак на ней.
    fn full_tier(&mut self, manifest: &Path, delegated: bool) -> Result<(String, usize), Fail> {
        let target = self.target.clone();
        // Обещанная потребителям невыразимость проверяется на обещанном им
        // компиляторе (решение 12).
        let msrv = fs::read_to_string(manifest)
            .ok()
            .and_then(|text| minimum_rust(&text))
            .ok_or_else(|| {
                start_fail(
                    "no rust-version in the tree's Cargo.toml — the minimum version is not checked",
                )
            })?;
        let toolchain = format!("+{msrv}");

        if !delegated {
            let mut msrv_check = self.cargo(&self.build_dir("msrv"));
            msrv_check
                .arg(&toolchain)
                .args(["check", "--manifest-path"])
                .arg(manifest)
                .args(["--workspace", "--all-targets", "--locked", JSON]);
            let label = format!("cargo {toolchain} check --all-targets");
            self.cargo_step(&label, "msrv-check", &mut msrv_check)?;
        }

        self.probe_codes(
            "msrv-probe",
            &self.build_dir("msrv-probe"),
            Some(&toolchain),
        )?;
        let mut msrv_attacks = self.cargo(&self.build_dir("msrv-attacks"));
        msrv_attacks
            .arg(&toolchain)
            .env("RUSTC_BOOTSTRAP", "1")
            .args(["test", "--manifest-path"])
            .arg(manifest)
            .args(["--workspace", "--doc", "--no-fail-fast", "--locked"]);
        let label = format!("attacks on {msrv}: cargo test --doc");
        let log = self.cargo_step(&label, "msrv-attacks", &mut msrv_attacks)?;
        let on = format!("on {msrv} ");
        let msrv_attacks = attacks::count_attacks(&log, &on)?;
        attacks::check_floor(&self.config, msrv_attacks, &on)?;

        // Политика по сохранённой базе, без сети: коммит от сети не зависит.
        // Базу обновляет `push-check`; без базы шаг отказывает (решение 13). Шаг
        // заменяется командой проекта, когда она задана (решение 28).
        if !delegated {
            let policy = self.tree.join(layout::DENY_POLICY);
            if !policy.is_file() {
                return Err(fail(
                    "no deny.toml in the tree — no dependency policy is set (decision 13)",
                ));
            }
            if !installed("cargo-deny") {
                return Err(start_fail(
                    "cargo-deny is not installed — cargo install cargo-deny --locked",
                ));
            }
            let mut deny = self.cargo(&target);
            deny.args(["deny", "--manifest-path"])
                .arg(manifest)
                .arg("--config")
                .arg(&policy)
                .args(["--frozen", "check"]);
            self.cargo_step("cargo deny check", "deny", &mut deny)?;
        }
        Ok((msrv, msrv_attacks))
    }

    /// Ночной прогон (`--nightly`, ADR-2026-082): только ночные добавочные шаги,
    /// весь остальной ярус не идёт. Без ночных шагов в настройке прогон отказывает:
    /// пустой «зелёный» ночной прогон выдавал бы отсутствие проверки за её
    /// прохождение.
    fn check_nightly(self) -> Result<Verdict, Fail> {
        let steps = self.extra_selected();
        if steps.is_empty() {
            return Err(start_fail(
                "no nightly steps in dacc.toml — nothing to run (step_<name>_tier = \"nightly\")",
            ));
        }
        self.extra_versions(&steps)?;
        let passed = self.extra_run(&steps)?;
        Ok(Verdict {
            passed,
            total: steps.len(),
            skipped: Vec::new(),
            attacks: None,
            msrv: None,
            msrv_attacks: None,
            journal_only: false,
            records_tier: None,
            extra: None,
            tests_profile: None,
            tests_count: None,
            nightly: Some(steps.into_iter().map(|step| step.name).collect()),
        })
    }

    /// Калитка журнала: дерево без журнала уже проверено, осталось собрать
    /// крейт документов — сборка сворачивает журнал (решение 15).
    pub(super) fn check_journal_build(mut self) -> Result<Verdict, Fail> {
        let manifest = self.tree.join(self.config.doc_manifest());
        if !manifest.is_file() {
            return Err(start_fail(format!(
                "no {} in the tree — the journal cannot be folded",
                self.config.doc_manifest()
            )));
        }
        let target = self.target.clone();
        let mut build = self.cargo(&target);
        build
            .args(["check", "--manifest-path"])
            .arg(&manifest)
            .args(["--locked", JSON]);
        self.cargo_step("journal fold: cargo check doc", "journal-check", &mut build)?;
        Ok(Verdict {
            passed: self.passed,
            total: JOURNAL_ONLY_TOTAL,
            skipped: self.skipped.into_iter().map(str::to_owned).collect(),
            attacks: None,
            msrv: None,
            msrv_attacks: None,
            journal_only: true,
            records_tier: None,
            extra: None,
            tests_profile: None,
            tests_count: None,
            nightly: None,
        })
    }

    /// Делегированный шаг: команда проекта из настройки проверяемого дерева.
    /// Её отказ — отказ калитки, и текст называет команду и код возврата. Когда
    /// команды нет, стандартные шаги cargo выполняет сама калитка; когда есть —
    /// команда заменяет их (решение 28).
    fn project_command(&mut self) -> Result<(), Fail> {
        let Some(words) = self.config.gate_command.clone() else {
            return Ok(());
        };
        let (program, args) = words
            .split_first()
            .ok_or_else(|| start_fail("gate_command is empty"))?;
        // Команда выполняется в проверяемом дереве и с той же гигиеной
        // окружения, что и cargo: её дочерний git не пишет в индекс коммита,
        // ради которого запущен хук.
        let mut command = tree_command(program, &self.tree);
        no_color(&mut command);
        command.args(args);
        let label = format!("project command: {}", words.join(" "));
        self.cargo_step(&label, "project", &mut command)?;
        Ok(())
    }
}

/// Минимальная версия из `rust-version = "1.83"` в виде тулчейна `1.83.0`.
fn minimum_rust(manifest: &str) -> Option<String> {
    manifest.lines().find_map(|line| {
        let version = line.strip_prefix("rust-version = \"")?.strip_suffix('"')?;
        let parts: Vec<&str> = version.split('.').collect();
        let numeric = parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
        match (numeric, parts.len()) {
            (true, 2) => Some(format!("{version}.0")),
            (true, 3) => Some(version.to_owned()),
            _ => None,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Число шагов в вердикте — правда: команда проекта заменяет шесть
    /// стандартных шагов cargo и добавляет себя (решение 28); ярус коммита не
    /// исполняет полный ярус (решение 33).
    #[test]
    fn the_project_command_replaces_the_cargo_steps_in_the_total() {
        let mut config = Config::default();
        assert_eq!(total(&config, true), DACC_TOTAL);
        assert_eq!(total(&config, false), DACC_TOTAL - FULL_TIER_STEPS);
        config.gate_command = Some(vec!["make".to_owned(), "check".to_owned()]);
        assert_eq!(total(&config, true), DACC_TOTAL - DELEGATED_STEPS + 1);
        assert_eq!(total(&config, false), DACC_TOTAL - DELEGATED_STEPS);
    }

    #[test]
    fn minimum_rust_becomes_a_toolchain() {
        assert_eq!(
            minimum_rust("[workspace.package]\nrust-version = \"1.83\"\n").as_deref(),
            Some("1.83.0")
        );
        assert_eq!(
            minimum_rust("rust-version = \"1.83.2\"").as_deref(),
            Some("1.83.2")
        );
        assert_eq!(minimum_rust("rust-version.workspace = true"), None);
        assert_eq!(minimum_rust("rust-version = \"1.x\""), None);
    }
}
