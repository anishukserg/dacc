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
