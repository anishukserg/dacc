//! Проба сверки кодов ошибок (решение 12): файлы пробы и её запуск.

use super::{fail, read_lossy, run_logged, show_failure, start_fail, Fail, Gate};
use std::fs;
use std::path::{Path, PathBuf};

/// Манифест пробы сверки кодов: собственное рабочее пространство, чтобы cargo
/// не искал родительское.
const PROBE_MANIFEST: &str = r#"[package]
name = "dacc-gate-probe"
version = "0.0.0"
edition = "2021"
publish = false

[workspace]
"#;

/// Проба сверки кодов: неверный код обязан упасть, верный — пройти.
const PROBE_LIB: &str = r#"//! Probe for error code matching in attacks (decision 12).
//!
//! Wrong code: the body yields E0308 while E0080 is declared — must fail.
//!
//! ```compile_fail,E0080
//! let _: u32 = "not a number";
//! ```
//!
//! Right code: the same body — must pass.
//!
//! ```compile_fail,E0308
//! let _: u32 = "not a number";
//! ```
"#;

impl Gate {
    /// Файлы пробы; перезаписываются только при изменении, иначе проба
    /// пересобиралась бы на каждом прогоне.
    pub(super) fn write_probe(&self) -> Result<(), Fail> {
        let probe = self.target.join("probe");
        let write = |path: PathBuf, text: &str| -> Result<(), Fail> {
            if fs::read(&path).is_ok_and(|current| current == text.as_bytes()) {
                return Ok(());
            }
            fs::create_dir_all(path.parent().unwrap_or(&probe))
                .and_then(|()| fs::write(&path, text))
                .map_err(|error| start_fail(format!("probe not written: {error}")))
        };
        write(probe.join("Cargo.toml"), PROBE_MANIFEST)?;
        write(probe.join("src").join("lib.rs"), PROBE_LIB)
    }

    /// Проба сверки кодов тулчейном дерева или явным `toolchain`.
    pub(super) fn probe_codes(
        &self,
        log: &str,
        build: &Path,
        toolchain: Option<&str>,
    ) -> Result<(), Fail> {
        let mut command = self.cargo(build);
        if let Some(toolchain) = toolchain {
            command.arg(toolchain);
        }
        command
            .env("RUSTC_BOOTSTRAP", "1")
            .args(["test", "--manifest-path"])
            .arg(self.target.join("probe").join("Cargo.toml"))
            .arg("--doc");
        let step = log;
        let log = self.target.join(format!("{log}.log"));
        run_logged(&mut command, &log)?;
        let text = read_lossy(&log);
        let wrong_code_refused = text.contains("Some expected error codes were not found");
        let one_of_each = text
            .lines()
            .any(|line| line.starts_with("test result: FAILED. 1 passed; 1 failed;"));
        if wrong_code_refused && one_of_each {
            return Ok(());
        }
        show_failure(step, &log);
        let on = toolchain.map(|t| format!(" on {t}")).unwrap_or_default();
        Err(fail(format!(
            "error code matching in attacks does not work{on} — attacks would pass vacuously (decision 12)"
        )))
    }
}
