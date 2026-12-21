//! Добавочные шаги калитки как ручка ослабления (ADR-2026-082, работа w-gate-extra-steps,
//! w-rules-protection): ключи шагов и закреплённые версии под защитой. Любая правка шага —
//! убранный или добавленный шаг, новая команда, другой ярус, другой или снятый тайм-аут, введённая,
//! изменённая или снятая версия — ослабляет и требует трейлер `Dacc-Loosen`.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(elided_lifetimes_in_paths, reason = "LINT-DEBT: 5 мест на 2026-12-15")]

use crate::common;

use common::{Run, TempRepo};

const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";

/// Шаг `a` с ярусом, командой и необязательными ключами `rest`; пустой `rest`
/// у `None` — без шага.
fn toml(step: Option<(&str, &str, &str)>) -> String {
    let floor = "doctest_floor = \"47\"\n";
    match step {
        None => floor.to_owned(),
        Some((command, tier, rest)) => format!(
            "{floor}extra_steps = \"a\"\nstep_a_command = \"{command}\"\nstep_a_tier = \"{tier}\"\n{rest}"
        ),
    }
}

/// Шаг: команда, ярус и остальные ключи.
type Step<'a> = Option<(&'a str, &'a str, &'a str)>;

/// Репозиторий с базовым коммитом, где объявлен шаг `step`.
fn base(name: &str, step: Step) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    // Дерево закрепляет dacc-work 1.0.0: инструмент той же версии (ADR-2026-076).
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", &toml(step));
    repo.install_commit_msg_hook();
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    repo
}

/// Коммит `dacc.toml` с шагом `to` поверх базы с шагом `from`.
fn change(name: &str, from: Step, to: Step, trailer: Option<&str>) -> Run {
    let repo = base(name, from);
    repo.write("dacc.toml", &toml(to));
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let file = repo.outside(
        "message.txt",
        &format!("[FEAT](cli): шаги калитки\n\nDacc-Work: w-dec\n{extra}"),
    );
    repo.tool(&[
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
        "dacc.toml",
    ])
}

/// Без трейлера — отказ `loosening-unstated` с ручкой `knob`; с трейлером — коммит.
fn loosens(name: &str, from: Step, to: Step, knob: &str) {
    let run = change(&format!("{name}-bare"), from, to, None);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains(knob), "{out}");
    let run = change(
        &format!("{name}-stated"),
        from,
        to,
        Some("Dacc-Loosen: проверка шага заменена осознанно"),
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

const STEP: Step = Some((
    "true",
    "land",
    "step_a_timeout = \"60\"\nstep_a_version = \"tool 1\"\n",
));

#[test]
fn a_removed_step_is_a_loosening() {
    loosens("extra-removed", STEP, None, "extra step `a` removed");
}

#[test]
fn a_changed_command_is_a_loosening() {
    let to = Some((
        "echo ok",
        "land",
        "step_a_timeout = \"60\"\nstep_a_version = \"tool 1\"\n",
    ));
    loosens("extra-command", STEP, to, "extra step `a` command changed");
}

#[test]
fn a_lowered_tier_is_a_loosening() {
    let to = Some((
        "true",
        "nightly",
        "step_a_timeout = \"60\"\nstep_a_version = \"tool 1\"\n",
    ));
    loosens(
        "extra-tier",
        STEP,
        to,
        "extra step `a` tier lowered (land → nightly)",
    );
}

#[test]
fn a_longer_or_removed_timeout_is_a_loosening() {
    let longer = Some((
        "true",
        "land",
        "step_a_timeout = \"61\"\nstep_a_version = \"tool 1\"\n",
    ));
    loosens(
        "extra-longer",
        STEP,
        longer,
        "extra step `a` timeout raised (60 s → 61 s)",
    );
    let none = Some(("true", "land", "step_a_version = \"tool 1\"\n"));
    loosens(
        "extra-unlimited",
        STEP,
        none,
        "extra step `a` timeout removed",
    );
}

#[test]
fn a_changed_or_removed_version_pin_is_a_loosening() {
    let changed = Some((
        "true",
        "land",
        "step_a_timeout = \"60\"\nstep_a_version = \"tool 2\"\n",
    ));
    loosens(
        "extra-pin-changed",
        STEP,
        changed,
        "extra step `a` version pin changed (tool 1 → tool 2)",
    );
    let none = Some(("true", "land", "step_a_timeout = \"60\"\n"));
    loosens(
        "extra-pin-removed",
        STEP,
        none,
        "extra step `a` version pin removed",
    );
}

/// Ужесточение от ослабления не отличают (решение 82, «Четвёртое»): новый шаг, ярус выше, предел
/// меньше и новая закреплённая версия — тоже ручки.
#[test]
fn tightening_a_step_is_a_loosening_too() {
    loosens("extra-added", None, STEP, "extra step `a` added");
    let higher = Some((
        "true",
        "commit",
        "step_a_timeout = \"60\"\nstep_a_version = \"tool 1\"\n",
    ));
    loosens(
        "extra-higher",
        STEP,
        higher,
        "extra step `a` tier raised (land → commit)",
    );
    let shorter = Some((
        "true",
        "land",
        "step_a_timeout = \"30\"\nstep_a_version = \"tool 1\"\n",
    ));
    loosens(
        "extra-shorter",
        STEP,
        shorter,
        "extra step `a` timeout lowered (60 s → 30 s)",
    );
    let loose = Some(("true", "land", ""));
    let pinned = Some((
        "true",
        "land",
        "step_a_timeout = \"60\"\nstep_a_version = \"tool 1\"\n",
    ));
    loosens(
        "extra-pinned",
        loose,
        pinned,
        "extra step `a` version pin set (tool 1)",
    );
}

/// Правка, не меняющая настройку шагов, свободна: порядок ключей и комментарий.
#[test]
fn an_edit_that_leaves_the_steps_as_they_were_is_free() {
    let reordered = "# шаг\ndoctest_floor = \"47\"\nstep_a_version = \"tool 1\"\nstep_a_timeout = \"60\"\nstep_a_tier = \"land\"\nstep_a_command = \"true\"\nextra_steps = \"a\"\n";
    let repo = base("extra-same", STEP);
    repo.write("dacc.toml", reordered);
    let file = repo.outside(
        "message.txt",
        "[FEAT](cli): шаги калитки\n\nDacc-Work: w-dec\n",
    );
    let message = file.display().to_string();
    let run = repo.tool(&["commit", "--no-regen", "-F", &message, "--", "dacc.toml"]);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Шаг с базой `base.txt`: ключ базы — часть остатка настроек шага.
const WITH_BASE: Step = Some(("true", "land", "step_a_baseline = \"base.txt\"\n"));

/// Снятая база и база другим путём — ручки; введённая у шага без базы — ужесточение, ручки нет.
#[test]
fn a_removed_or_changed_baseline_key_is_a_loosening_and_a_new_one_is_not() {
    loosens(
        "extra-base-removed",
        WITH_BASE,
        Some(("true", "land", "")),
        "extra step `a` baseline removed (base.txt)",
    );
    let other = Some(("true", "land", "step_a_baseline = \"other.txt\"\n"));
    loosens(
        "extra-base-changed",
        WITH_BASE,
        other,
        "extra step `a` baseline changed (base.txt → other.txt)",
    );
    let run = change(
        "extra-base-set",
        Some(("true", "land", "")),
        WITH_BASE,
        None,
    );
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Смена адаптера строк базы — ручка: проверка шага стала другой. Ключ `_adapter` требует
/// `_baseline`.
#[test]
fn a_changed_adapter_is_a_loosening() {
    let with_adapter = |keys: &'static str| Some(("true", "land", keys));
    loosens(
        "extra-adapter-changed",
        with_adapter("step_a_baseline = \"base.txt\"\nstep_a_adapter = \"cargo-metadata\"\n"),
        with_adapter("step_a_baseline = \"base.txt\"\nstep_a_adapter = \"cargo-dupes\"\n"),
        "extra step `a` adapter changed (cargo-metadata → cargo-dupes)",
    );
}

/// Коммит файла базы `base.txt` с текстом `after` поверх базового коммита, где файл — `before`.
fn edit_baseline(name: &str, before: &str, after: &str, trailer: Option<&str>) -> Run {
    let repo = base(name, WITH_BASE);
    repo.write("base.txt", before);
    repo.git(&["add", "base.txt"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база шага",
        "-m",
        "Dacc-Work: w-dec\nDacc-Loosen: исходная база",
    ]);
    repo.write("base.txt", after);
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    let file = repo.outside(
        "message.txt",
        &format!("[FEAT](cli): база шага\n\nDacc-Work: w-dec\n{extra}"),
    );
    let message = file.display().to_string();
    repo.tool(&["commit", "--no-regen", "-F", &message, "--", "base.txt"])
}

/// Рост файла базы шага — ручка (как у `quality_baselines`), удаление строк — нет.
#[test]
fn a_grown_step_baseline_is_a_loosening_and_a_shrunk_one_is_not() {
    let run = edit_baseline("extra-file-grew", "a\tx\n", "a\tx\nb\ty\n", None);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains("quality baseline grew: base.txt"), "{out}");
    let run = edit_baseline(
        "extra-file-grew-stated",
        "a\tx\n",
        "a\tx\nb\ty\n",
        Some("Dacc-Loosen: долг принят осознанно"),
    );
    assert_eq!(run.code, 0, "{}", run.output());
    let run = edit_baseline("extra-file-shrunk", "a\tx\nb\ty\n", "b\ty\n", None);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Один коммит вводит ключ базы и сам файл с непустыми строками: базу судит настройка родителя,
/// где ключа ещё нет, поэтому рост файла в этом коммите — не ручка.
#[test]
fn a_baseline_introduced_with_its_file_in_one_commit_is_not_a_loosening() {
    let repo = base("extra-base-with-file", Some(("true", "land", "")));
    repo.write("dacc.toml", &toml(WITH_BASE));
    repo.write("base.txt", "a\tx\nb\ty\n");
    let file = repo.outside(
        "message.txt",
        "[FEAT](cli): шаг с базой\n\nDacc-Work: w-dec\n",
    );
    let message = file.display().to_string();
    let run = repo.tool(&[
        "commit",
        "--no-regen",
        "-F",
        &message,
        "--",
        "dacc.toml",
        "base.txt",
    ]);
    assert_eq!(run.code, 0, "{}", run.output());
}
