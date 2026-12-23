//! Ярус записей калитки (ADR-2026-077, работа w-gate-records-tier): третий
//! ярус, короче яруса коммита.
//!
//! Замер по сессиям DACC с 2026-10-18: коммиты только записей реестра шли
//! дольше коммитов с кодом, хотя код они не меняли. Ярус сокращает цену
//! проверки, а не проверку: шаги формы и свежести те же, что в ярусе коммита
//! (внешние имена, ссылки markdown, журнал, директивы, снимок и проекции, правила,
//! заметки об обновлении, заявки, уровни, форматирование), а сборка реестра с
//! проверками — clippy, тесты nextest и документация — идёт по пакету реестра и
//! крейтам рабочего пространства, которые от него зависят (`records_graph`).
//! Проба кодов и атаки не идут: код и записи `guarantee`, которые на них влияют,
//! ведут на обычный ярус.
//!
//! Ярус просит хук флагом `--records-tier`, а выбирает по списку путей коммита
//! (`hooks::tier`): калитка видит дерево, а не разность с HEAD. Калитка не
//! верит просьбе вслепую: всё, чего она не может исполнить, ведёт на обычный
//! ярус коммита, а причина печатается строкой `records tier: <причина> — commit
//! tier`. Таких причин три: проект с `gate_command` (калитка проекта делает то,
//! чего DACC не знает), метаданные рабочего пространства не прочитаны, реестр не
//! член рабочего пространства либо его зависимых нельзя определить. Флаг
//! `--commit-tier` главнее просьбы. `--full` и `--journal-only` ярус не
//! затрагивают: приземление идёт полным ярусом, как прежде.
//!
//! Вердикт называет ярус: `GATE OK (records tier: N of M; checked: <пакеты>)`,
//! в JSON — `"tier":"records"` и `"packages"`. Вердикт обычного яруса не
//! меняется ни на байт.

use super::cargo_steps::{Scope, NEXTEST};
use super::records_graph::checked_packages;
use super::runner::installed;
use super::{start_fail, Fail, Gate, Verdict};
use crate::{layout, workspace};

/// Число шагов яруса записей: десять шагов формы и свежести (проекции правил и
/// правила считаются двумя), форматирование, clippy, тесты и документация.
pub(super) const RECORDS_TOTAL: usize = 14;

impl Gate {
    /// Пакеты яруса записей, если калитка может его исполнить; иначе `None` и
    /// строка с причиной. Решение принимается после дешёвых шагов: их отказы
    /// у обоих ярусов одни, и метаданные читаются только для шагов cargo.
    pub(super) fn records_packages(&self) -> Option<Vec<String>> {
        let refuse = |why: &str| {
            println!("records tier: {why} — commit tier");
            None
        };
        if self.config.gate_command.is_some() {
            return refuse("gate_command is set: the project's own gate runs");
        }
        let registry = self.tree.join(self.config.doc_manifest());
        match workspace::metadata(&self.tree)
            .and_then(|metadata| checked_packages(&metadata, &registry))
        {
            Ok(packages) => Some(packages),
            Err(why) => refuse(&why),
        }
    }

    /// Шаги cargo яруса записей по пакетам реестра и зависимых.
    pub(super) fn records_steps(mut self, packages: Vec<String>) -> Result<Verdict, Fail> {
        let manifest = self.tree.join(layout::MANIFEST);
        if !manifest.is_file() {
            return Err(start_fail(
                "no Cargo.toml in the tree — the build does not start",
            ));
        }
        // Инструмент шага тестов проверяется до долгих шагов, как у яруса коммита.
        if !installed(NEXTEST) {
            return Err(start_fail(
                "cargo-nextest is not installed — cargo install --locked cargo-nextest",
            ));
        }
        self.remote_settings()?;
        println!(
            "records tier: the registry and its dependents ({}); the code probe and the attacks are not run",
            packages.join(", ")
        );
        let scope = Scope::Packages(&packages);
        self.fmt_step(&manifest)?;
        self.clippy_step(&manifest, &scope)?;
        let tests = self.tests_step(&manifest, &scope)?;
        self.doc_step(&manifest, &scope)?;
        Ok(Verdict {
            passed: self.passed,
            total: RECORDS_TOTAL,
            skipped: self.skipped.into_iter().map(str::to_owned).collect(),
            attacks: None,
            msrv: None,
            msrv_attacks: None,
            journal_only: false,
            records_tier: Some(packages),
            extra: None,
            tests_profile: None,
            tests_count: tests.count,
            nightly: None,
        })
    }
}
