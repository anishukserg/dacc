//! `cargo dacc sweep [--dry-run] [--format json]` — чистка каталогов сборки по журналу использования
//! сейчас (работа w-build-dir-sweep, ADR-2026-086, п. «Восьмое»): все каталоги сборки проекта, где
//! dacc ведёт журнал (`target`, названный cargo, и каталоги калитки `target/gate*`), без часовой
//! отметки. `--dry-run` только перечисляет, что удалилось бы. Окно — ключ `sweep_keep_days` из
//! `dacc.toml`; нет ключа — отказ с кодом `sweep-off`: чистка выключена, и окна нет.
//!
//! Вывод: человеку — строка на каталог и вердикт последней строкой (`SWEEP OK (…)` либо
//! `SWEEP REFUSED: …`); с `--format json` последняя строка — `dacc-outcome`, а перечень лежит в его
//! `data.sweep` объектом `dacc-sweep`. Каталог, отказанный защитой пути, даёт код выхода 1; занятый
//! замок cargo профиль только пропускает (код 0, причина названа в строке).

use super::{run, scan_format};
use crate::format::Format;
use crate::render::Report as Rendered;
use crate::sweep::{self, SweepPlan, SweepReport, Tree};
use crate::work::{usage, Refusal};
use crate::{code, outcome};
use std::ffi::OsString;
use std::path::Path;

const SWEEP_FORM: &str = "sweep [--dry-run] [--format json]";

pub(super) fn run(args: &[OsString]) -> Result<u8, Refusal> {
    let dry_run = args.iter().any(|arg| arg == "--dry-run");
    let rest: Vec<OsString> = args
        .iter()
        .filter(|arg| *arg != "--dry-run")
        .cloned()
        .collect();
    let format = scan_format(&rest, SWEEP_FORM)?;
    let dir = Path::new(".");
    let tree = Tree::open(dir);
    let Some(window_days) = tree.keep_days else {
        return Err(usage(
            code::SWEEP_OFF,
            "sweep: the key sweep_keep_days is not set in dacc.toml, so the sweep is off",
        ));
    };
    let mut bases = vec![tree.root.join("target")];
    bases.extend(run::target_directory(dir, None));
    let home = sweep::home();
    let plan = SweepPlan {
        window_days,
        now: sweep::now(),
        dry_run,
        root: &tree.root,
        home: home.as_deref(),
    };
    let reports: Vec<SweepReport> = sweep::known_dirs(&bases)
        .iter()
        .map(|known| sweep::sweep_marked(known, &plan))
        .collect();
    Ok(answer(
        &reports,
        window_days,
        dry_run,
        format == Format::Json,
    ))
}

/// Ответ: данные исхода, строки и вердикт.
fn answer(reports: &[SweepReport], keep_days: u64, dry_run: bool, json: bool) -> u8 {
    let removed: usize = reports.iter().map(|report| report.removed).sum();
    let bytes: u64 = reports.iter().map(|report| report.bytes).sum();
    let refused: Vec<&SweepReport> = reports
        .iter()
        .filter(|report| report.refused.is_some())
        .collect();
    let dirs: Vec<String> = reports.iter().map(SweepReport::as_json).collect();
    outcome::data(
        "sweep",
        format!(
            "{{\"schema\":\"dacc-sweep\",\"dry_run\":{dry_run},\"keep_days\":{keep_days},\"removed\":{removed},\"bytes\":{bytes},\"refused\":{},\"dirs\":[{}]}}",
            refused.len(),
            dirs.join(",")
        ),
    );
    if !json {
        for report in reports {
            println!("{}", report.line());
        }
    }
    if let Some(first) = refused.first() {
        let why = first.refused.as_deref().unwrap_or_default();
        let reason = format!(
            "{} of {} directories refused: {why}",
            refused.len(),
            reports.len()
        );
        outcome::failed(code::SWEEP_REFUSED, &reason);
        if !json {
            print!(
                "{}",
                Rendered::new("SWEEP REFUSED", code::SWEEP_REFUSED, &reason).text()
            );
        }
        return 1;
    }
    if !json {
        let what = if dry_run {
            "dry run, would remove"
        } else {
            "removed"
        };
        let noun = if reports.len() == 1 {
            "directory"
        } else {
            "directories"
        };
        println!(
            "SWEEP OK ({} {noun}, {what} {removed} entries, {} MB)",
            reports.len(),
            bytes.div_ceil(1 << 20)
        );
    }
    0
}
