//! `check_crate!()`: the tree-shape rules checked while the crate compiles.
//!
//! Put one call in the crate root:
//!
//! ```text
//! dacc_rules_macro::check_crate!();
//! ```
//!
//! The macro reads the workspace projection `dacc.rules` (required) and the
//! crate's own `dacc.allow` (optional, only crates with known debt have one),
//! runs `dacc_rules::check_member` on the crate directory, and turns every line
//! of the verdict into a `compile_error!`. The member name is the package name
//! cargo gives the compiler (`CARGO_PKG_NAME`); a rule limited to `members`
//! applies only to the crates whose package name its name patterns select
//! (`*`, `?`, a leading `!` excludes). The directory of the file with the
//! call is the one walked: `src/` for `src/lib.rs`, the whole crate directory
//! for a root such as `lib.rs` (`dacc-doc`). The other cargo targets of the
//! crate are always included: its `tests/`, `benches/` and `examples/`
//! directories and the file `build.rs`, at the default paths below the crate
//! directory (a path that `Cargo.toml` overrides is not followed). They count
//! as production files: only `tests/`, `tests.rs` and `*_tests.rs` are test
//! paths by default, and a rule that wants `benches/**` judged as tests says
//! so in its `tests` field. Those targets are not compiled with the library,
//! so rustc does not track them: editing only a file there does not rerun the
//! check, and the gate, which walks the same files, is the judge that catches
//! it. The call is therefore valid only in a file directly in the crate
//! directory or in its `src/`. The text is the verdict of
//! `dacc-rules` verbatim, so the build and the gate say the same thing.
//!
//! Each projection that was read is also included with `include_bytes!`, so
//! rustc records it in the dependency info and edits to it rerun the check.
//! A `dacc.allow` that does not exist yet cannot be tracked this way: adding
//! the first one is picked up by the next rebuild of the crate.
//!
//! In a packaged crate the macro expands to nothing. `cargo package` always
//! writes `Cargo.toml.orig` next to `Cargo.toml`; a source checkout never has
//! it, and its presence marks a dependency built from a registry. The rules
//! guard the producer's source tree, and the producer's gate enforces them
//! before publishing; a consumer building the dependency gains nothing from
//! judging it again, and `dacc.rules` is not in the package anyway. So the form
//! is verified on the producer's tree at publish time, not on every build. In a
//! source tree a missing `dacc.rules` stays a compile error.
//!
//! The macro never prints: no stdout, no stderr, no `cargo::warning`. It fails
//! closed — an unreadable or malformed projection is a compile error, not a
//! skipped check. Written on `proc_macro` alone, without `syn`.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::map_err_ignore, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use proc_macro::{Literal, Span, TokenStream};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

mod locate;
#[cfg(test)]
mod tests;

/// Checks the rules of `dacc.rules` against the crate that contains the call.
///
/// The call goes in the crate root, as an item: `dacc::check_crate!();`. Any
/// violation, stale `dacc.allow` entry or unreadable projection fails the build
/// with one error per line of the verdict.
#[proc_macro]
pub fn check_crate(input: TokenStream) -> TokenStream {
    let mut report = Report::default();
    if input.is_empty() {
        run(&mut report);
    } else {
        report
            .errors
            .push("check_crate! takes no arguments — write `check_crate!();`".to_owned());
    }
    report.into_tokens()
}

/// Что макрос выдаёт: прочитанные проекции (под отслеживание) и ошибки.
#[derive(Default)]
struct Report {
    tracked: Vec<PathBuf>,
    errors: Vec<String>,
}

impl Report {
    /// `include_bytes!` на каждую прочитанную проекцию и `compile_error!` на ошибку.
    fn into_tokens(self) -> TokenStream {
        let mut source = String::new();
        for path in &self.tracked {
            match path.to_str() {
                Some(text) => source.push_str(&format!(
                    "const _: &[u8] = include_bytes!({});\n",
                    Literal::string(text)
                )),
                None => source.push_str(&compile_error(&format!(
                    "{}: check: non-UTF-8 path — move the workspace to a UTF-8 path",
                    path.display()
                ))),
            }
        }
        for error in &self.errors {
            source.push_str(&compile_error(error));
        }
        // Токены разбираются из текста целиком из литералов и `compile_error!`;
        // позиции у них — место вызова макроса.
        source.parse().unwrap_or_else(|_| {
            "compile_error!(\"check_crate! produced invalid output\");"
                .parse()
                .unwrap_or_default()
        })
    }
}

fn compile_error(message: &str) -> String {
    format!("compile_error!({});\n", Literal::string(message))
}

/// Вся работа макроса. Любой сбой — ошибка в отчёте, а не пропуск проверки.
fn run(report: &mut Report) {
    let Some(call_file) = Span::call_site().local_file() else {
        report.errors.push(
            "check_crate! cannot locate the source file of its call — call it from the crate root file"
                .to_owned(),
        );
        return;
    };
    let locate::CrateRoot {
        dir: crate_dir,
        root_file,
    } = match locate::crate_root(&call_file) {
        Ok(root) => root,
        Err(error) => {
            report.errors.push(error);
            return;
        }
    };
    // Упакованный крейт (`cargo package` кладёт `Cargo.toml.orig`) не судится:
    // форму дерева производителя проверила его калитка при выпуске.
    if locate::is_packaged(&crate_dir) {
        return;
    }
    let workspace = match locate::workspace_root(&crate_dir) {
        Ok(dir) => dir,
        Err(error) => {
            report.errors.push(error);
            return;
        }
    };
    let rules = read_rules(&workspace.join("dacc.rules"), report);
    let allow = read_allow(&crate_dir.join("dacc.allow"), report);
    if let (Some(rules), Some(allow)) = (rules, allow) {
        // Имя члена — пакет, который собирает cargo; правило с `members` сверяется с ним, а не с
        // каталогом. Без имени такое правило не судить нельзя: оно либо судило бы все крейты, либо
        // ни одного.
        let member = std::env::var("CARGO_PKG_NAME")
            .ok()
            .filter(|name| !name.is_empty());
        if member.is_none() && rules.iter().any(|rule| !rule.members.is_empty()) {
            report.errors.push(
                "check_crate! cannot read CARGO_PKG_NAME, and a rule is limited to members — build the crate with cargo"
                    .to_owned(),
            );
            return;
        }
        let verdict =
            dacc_rules::check_member(member.as_deref(), &crate_dir, &root_file, &rules, &allow);
        report.errors.extend(verdict.errors);
    }
}

const EMIT_HINT: &str = "run `cargo dacc emit rules`";

/// `dacc.rules` обязателен: без него правил нет, и это ошибка, а не «всё в норме».
fn read_rules(path: &Path, report: &mut Report) -> Option<Vec<dacc_rules::Rule>> {
    let shown = path.display();
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            report
                .errors
                .push(format!("{shown} not found — {EMIT_HINT}"));
            return None;
        }
        Err(error) => {
            report.errors.push(format!(
                "{shown}: cannot read ({:?}) — fix permissions or encoding",
                error.kind()
            ));
            return None;
        }
    };
    report.tracked.push(path.to_path_buf());
    match dacc_rules::parse_rules(&text) {
        Ok(rules) => Some(rules),
        Err(error) => {
            report
                .errors
                .push(format!("{shown}: {error} — {EMIT_HINT}"));
            None
        }
    }
}

/// `dacc.allow` необязателен: нет файла — нет известного долга.
fn read_allow(path: &Path, report: &mut Report) -> Option<Vec<dacc_rules::AllowEntry>> {
    let shown = path.display();
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Some(Vec::new()),
        Err(error) => {
            report.errors.push(format!(
                "{shown}: cannot read ({:?}) — fix permissions or encoding",
                error.kind()
            ));
            return None;
        }
    };
    report.tracked.push(path.to_path_buf());
    match dacc_rules::parse_allow(&text) {
        Ok(entries) => Some(entries),
        Err(error) => {
            report
                .errors
                .push(format!("{shown}: {error} — {EMIT_HINT}"));
            None
        }
    }
}
