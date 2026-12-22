//! Рычаг шага с адаптером `find-dup-defs` (работа w-gate-dup-defs): порог и каталоги стоят в команде
//! шага проекта, и правка команды — ручка ослабления; база шага растёт только с `Dacc-Loosen`.
//! Новых ручек у адаптера нет: это те, что уже у любого шага с базой.

use super::loosening_base::FLOOR;
use super::quality_files_loosening::{free, loosens};

const BASELINE_FILE: &str = "tools/baseline/dup-defs.txt";

/// Ключи шага `dup_defs` с командой `command`.
fn keys(command: &str) -> String {
    format!(
        "extra_steps = \"dup_defs\"\nstep_dup_defs_command = \"{command}\"\nstep_dup_defs_tier = \"commit\"\nstep_dup_defs_baseline = \"{BASELINE_FILE}\"\nstep_dup_defs_adapter = \"find-dup-defs\"\n"
    )
}

const COMMAND: &str = "find-dup-defs --only rs --json --error-thickness 0.3 crates doc";

/// Подъём порога и сужение каталогов — правка команды шага, то есть ручка.
#[test]
fn a_changed_threshold_or_directory_list_in_the_step_command_is_a_loosening() {
    let files = [(BASELINE_FILE, "a\n")];
    for (name, command) in [
        ("dd-threshold", COMMAND.replace("0.3", "0.5")),
        ("dd-dirs", COMMAND.replace(" doc", "")),
    ] {
        let text = format!("{FLOOR}{}", keys(&command));
        let edit = [("dacc.toml", text.as_str())];
        loosens(
            name,
            &keys(COMMAND),
            &files,
            &edit,
            "extra step `dup_defs` command changed",
        );
    }
}

/// База шага: добавленная строка — ручка, удаление свободно.
#[test]
fn the_baseline_of_the_step_grows_only_with_a_loosening() {
    let files = [(BASELINE_FILE, "a\nb\n")];
    loosens(
        "dd-grow",
        &keys(COMMAND),
        &files,
        &[(BASELINE_FILE, "a\nb\nc\n")],
        &format!("quality baseline grew: {BASELINE_FILE}"),
    );
    free(
        "dd-shrink",
        &keys(COMMAND),
        &files,
        &[(BASELINE_FILE, "a\n")],
    );
}

/// Шаг без адаптера был строже (код 1 — отказ): ввод адаптера, что читает код 1 как отчёт, — ручка,
/// хотя база и адаптер вводятся по отдельности свободно у прочих адаптеров.
#[test]
fn setting_the_adapter_on_a_plain_step_is_a_loosening() {
    let plain = format!(
        "extra_steps = \"dup_defs\"\nstep_dup_defs_command = \"{COMMAND}\"\nstep_dup_defs_tier = \"commit\"\n"
    );
    let text = format!("{FLOOR}{}", keys(COMMAND));
    loosens(
        "dd-adapter-set",
        &plain,
        &[],
        &[("dacc.toml", text.as_str()), (BASELINE_FILE, "")],
        "extra step `dup_defs` adapter set (find-dup-defs",
    );
}
