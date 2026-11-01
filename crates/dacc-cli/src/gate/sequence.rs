//! Последовательность шагов калитки: порядок шагов, итоговое число и
//! вердикт.

use super::runner::{installed, tree_command};
use super::{
    attacks, fail, start_fail, Fail, Gate, Verdict, DACC_TOTAL, DELEGATED_STEPS, FULL_TIER_STEPS,
    JOURNAL_ONLY_TOTAL,
};
use crate::config::Config;
use crate::layout;
use std::fs;

/// Шаги, запускающие rustc, получают структурные диагностики (решение 71,
/// w-gate-diag): отказ шага показывает digest ридера, а не окно строк. Шаги
/// атак и пробы кодов остаются текстовыми — их журналы считает калитка.
const JSON: &str = "--message-format=json";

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

        if !delegated {
            let mut fmt = self.cargo(&target);
            fmt.args(["fmt", "--manifest-path"])
                .arg(&manifest)
                .args(["--all", "--check"]);
            self.cargo_step("cargo fmt --check", "fmt", &mut fmt)?;
        }

        if !delegated {
            let mut clippy = self.cargo(&target);
            clippy
                .args(["clippy", "--manifest-path"])
                .arg(&manifest)
                .args([
                    "--workspace",
                    "--all-targets",
                    "--locked",
                    JSON,
                    "--",
                    "-D",
                    "warnings",
                ]);
            self.cargo_step("cargo clippy -D warnings", "clippy", &mut clippy)?;
        }

        // Doctest-атаки выполняются отдельным шагом под RUSTC_BOOTSTRAP.
        if !delegated {
            let mut test = self.cargo(&target);
            test.args(["test", "--manifest-path"]).arg(&manifest).args([
                "--workspace",
                "--all-targets",
                "--no-fail-fast",
                "--locked",
                JSON,
            ]);
            self.cargo_step("cargo test --all-targets", "test", &mut test)?;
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
            let mut doc = self.cargo(&target);
            doc.env("RUSTDOCFLAGS", "-D warnings")
                .args(["doc", "--manifest-path"])
                .arg(&manifest)
                .args(["--workspace", "--no-deps", "--locked", JSON]);
            self.cargo_step("cargo doc -D warnings", "doc", &mut doc)?;
        }

        // Полный ярус (решение 33): MSRV и зависимости — только при приземлении
        // работы. Ярус коммита их пропускает, и вердикт остаётся без msrv.
        let (msrv, msrv_attacks) = if self.full {
            // Обещанная потребителям невыразимость проверяется на обещанном им
            // компиляторе (решение 12).
            let msrv = fs::read_to_string(&manifest)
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
                    .arg(&manifest)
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
                .arg(&manifest)
                .args(["--workspace", "--doc", "--no-fail-fast", "--locked"]);
            let label = format!("attacks on {msrv}: cargo test --doc");
            let log = self.cargo_step(&label, "msrv-attacks", &mut msrv_attacks)?;
            let on = format!("on {msrv} ");
            let msrv_attacks = attacks::count_attacks(&log, &on)?;
            attacks::check_floor(&self.config, msrv_attacks, &on)?;

            // Политика по сохранённой базе, без сети: коммит от сети не зависит.
            // Базу обновляет pre-push; без базы шаг отказывает (решение 13). Шаг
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
                    .arg(&manifest)
                    .arg("--config")
                    .arg(&policy)
                    .args(["--frozen", "check"]);
                self.cargo_step("cargo deny check", "deny", &mut deny)?;
            }
            (Some(msrv), Some(msrv_attacks))
        } else {
            (None, None)
        };

        Ok(Verdict {
            passed: self.passed,
            total: total(&self.config, self.full),
            skipped: self.skipped,
            attacks: Some(attacks),
            msrv,
            msrv_attacks,
            journal_only: false,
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
            skipped: self.skipped,
            attacks: None,
            msrv: None,
            msrv_attacks: None,
            journal_only: true,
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
