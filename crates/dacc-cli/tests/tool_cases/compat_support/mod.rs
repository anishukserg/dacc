//! Общие помощники сценариев «инструмент новее дерева» (работа w-tool-tree-compat): маленький
//! репозиторий с закреплением `dacc-work`, каждым порождаемым файлом «выпуска закрепления» и
//! подменой версии инструмента.

#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::panic, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 12 мест на 2026-12-15")]

use crate::common::{Run, TempRepo};
use crate::regen_support::*;

/// Закрепление дерева: версия `dacc-work` в `Cargo.lock`.
pub const PIN: &str = "1.1.0";

/// Инструмент на минор новее закрепления.
pub const NEWER: [(&str, &str); 1] = [("DACC_TEST_TOOL_VERSION", "1.2.0")];

pub fn lock(version: &str) -> String {
    format!("version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"{version}\"\n")
}

/// Запись `upgrade!` выпуска 1.1.0: из неё порождается блок CHANGELOG.md.
pub const UPGRADE: &str = "use dacc_core::NonEmptyStr;\n\ndacc_work::upgrade!(\"u-probe\",\n    from: NonEmptyStr::new(\"1.0.0\"),\n    to: NonEmptyStr::new(\"1.1.0\"),\n    subject: NonEmptyStr::new(\"A probe record.\"),\n    how: NonEmptyStr::new(\"Nothing to do.\"),\n);\n";

/// Пустой блок 1.1.0: порождение его заполнит, то есть он устарел.
pub const CHANGELOG: &str =
    "# Changelog\n\n## 1.1.0\n\n<!-- dacc:upgrade-notes 1.1.0 -->\n<!-- /dacc:upgrade-notes -->\n";

/// Каждый порождаемый файл, который инструмент новее дерева переписал бы: AGENTS.md, снимок,
/// проекции и блок CHANGELOG.md.
pub const GENERATED: [&str; 4] = [
    "AGENTS.md",
    "doc/workspace.tsv",
    "dacc.rules",
    "CHANGELOG.md",
];

/// Корень члена с вызовом макроса; макрос объявлен тут же, чтобы член собирался.
pub const WITH_CALL: &str = "macro_rules! check_crate { () => {}; }\ncheck_crate!();\n";

/// Файл длиннее предела 5 строк, но не предела 8.
pub const BIG_FILE: &str =
    "//! Big.\nfn a() {}\nfn b() {}\nfn c() {}\nfn d() {}\nfn e() {}\nfn f() {}\n";

/// Репозиторий с закреплением `PIN` и каждым порождаемым файлом, который порождение
/// переписало бы: так выглядит дерево, чьи файлы породил выпуск закрепления. Два члена с
/// вызовом макроса, правило размера файла в пять строк, команда проекта вместо шагов cargo.
pub fn pinned_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    plan(&repo, false);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    for member in ["alpha", "beta"] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!("[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        );
        repo.write(
            &format!("crates/{member}/src/lib.rs"),
            &format!("//! Member.\n{WITH_CALL}"),
        );
    }
    repo.write("doc/rule/r-file-size.rs", &rule_record(5, &[]));
    repo.write("dacc.toml", "gate_command = \"true\"\n");
    repo.write("tracked.txt", "one\n");
    for target in ["workspace", "rules"] {
        let run = repo.tool(&["emit", target]);
        assert_eq!(run.code, 0, "{}", run.output());
    }
    base(&repo);

    repo.write("Cargo.lock", &lock(PIN));
    repo.write(
        "AGENTS.md",
        "# Agent directives\n\nthe text of the pinned release\n",
    );
    // Снимок: build-скрипт меняет строку члена (`build=yes`).
    repo.write("crates/alpha/build.rs", "fn main() {}\n");
    // Проекции: предел правила в записи выше, чем в `dacc.rules`.
    repo.write("doc/rule/r-file-size.rs", &rule_record(8, &[]));
    repo.write("doc/upgrade/u-probe.rs", UPGRADE);
    repo.write("CHANGELOG.md", CHANGELOG);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", "pinned"]);
    repo
}

pub fn read(repo: &TempRepo, path: &str) -> String {
    std::fs::read_to_string(repo.path(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Содержимое порождаемых файлов.
pub fn generated(repo: &TempRepo) -> Vec<String> {
    GENERATED.iter().map(|path| read(repo, path)).collect()
}

pub fn newer(repo: &TempRepo, args: &[&str]) -> Run {
    repo.tool_env(args, &NEWER)
}
