//! Общая часть тестов ослабления храповика правил (ADR-2026-061 и 068): исходное состояние с
//! хуком commit-msg, путь команды commit и проверки «ослабляет — нужен трейлер», «ужесточает —
//! не нужен». Файлы тестов подключают её через `#[path]` и пишут свои проекции правил.

// Каждый файл тестов пользуется своей частью помощников.
#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(elided_lifetimes_in_paths, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 12 мест на 2026-12-15")]

use crate::common::{Run, TempRepo};

pub const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
pub const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";
pub const LOCK: &str = "version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"1.0.0\"\n";
pub const HEADER: &str = "# порождено cargo dacc emit rules — не править\n";
pub const ALLOW_PATH: &str = "crates/a/dacc.allow";

/// Список долга члена `a`: один файл с `count` вхождениями.
pub fn allow(count: usize) -> String {
    format!("{HEADER}r-env\tsrc/query/a.rs\t{count}\tw-dec\n")
}

/// Пол долга тестов `doctest_floor`, с которого начинается `dacc.toml` базовых репозиториев.
pub const FLOOR: &str = "doctest_floor = \"47\"\n";
/// Значение поля `rules` компонента, освобождённого от правил.
pub const EXEMPT: &str =
    "RulesEntry::Exempt {\n        reason: NonEmptyStr::new(\"not wired yet\"),\n    }";
/// Исходный текст члена с вызовом `check_crate!` и без него.
pub const WITH_CALL: &str = "//! Член.\ndacc::check_crate!();\n";
pub const WITHOUT_CALL: &str = "//! Член.\n";
/// Снимок рабочего пространства из членов `a` и `b`.
pub const WORKSPACE_TSV: &str = "# порождено cargo dacc emit workspace — не править\na\tcrates/a\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\nb\tcrates/b\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\n";

/// Запись компонента члена `member`; `rules` — значение поля.
pub fn component(member: &str, rules: &str) -> String {
    format!(
        "dacc_work::component!(\"c-{member}\",\n    member: crate::workspace::{member},\n    subsystem: taxon!(Subsystem, Cli),\n    owner: taxon!(Team, Core),\n    rules: {rules},\n);\n"
    )
}

/// Дерево ослаблений без коммита: таксономия, работа `w-dec`, замок и версия инструмента dacc-work
/// 1.0.0 (ADR-2026-076), затем `files` (путь, текст; поздний путь перекрывает ранний).
pub fn tree(name: &str, files: &[(&str, &str)]) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", LOCK);
    repo.set_tool_version("1.0.0");
    for (path, text) in files {
        repo.write(path, text);
    }
    repo
}

/// Базовый коммит работы `w-dec` над деревом `tree(name, files)` с хуком commit-msg, хук commit-msg его судит.
pub fn started(name: &str, files: &[(&str, &str)]) -> TempRepo {
    let repo = tree(name, files);
    repo.install_commit_msg_hook();
    repo.commit_work("[CHORE](cli): база", "w-dec");
    repo
}

/// Исходное состояние: правило `from`, долг в три вхождения, коммит с хуком commit-msg.
pub fn base(name: &str, from: &str) -> TempRepo {
    started(
        name,
        &[
            ("dacc.toml", FLOOR),
            ("dacc.rules", from),
            (ALLOW_PATH, &allow(3)),
        ],
    )
}

pub fn message(trailer: Option<&str>) -> String {
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    format!("[FEAT](cli): правило\n\nDacc-Work: w-dec\n{extra}")
}

/// Путь команды commit: хук проверяет индекс.
pub fn commit(repo: &TempRepo, trailer: Option<&str>, paths: &[&str]) -> Run {
    let file = repo.outside("message.txt", &message(trailer));
    let mut args = vec![
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
    ];
    args.extend_from_slice(paths);
    repo.tool(&args)
}

/// Что меняет коммит: проекция правил или список долга.
pub enum Change<'a> {
    Rules(&'a str),
    Allow(String),
}

impl Change<'_> {
    fn apply(&self, repo: &TempRepo) -> &'static str {
        match self {
            Change::Rules(text) => {
                repo.write("dacc.rules", text);
                "dacc.rules"
            }
            Change::Allow(text) => {
                repo.write(ALLOW_PATH, text);
                ALLOW_PATH
            }
        }
    }
}

/// Ослабление отказывается без трейлера и с пустой причиной, принимается с причиной; ручка и
/// названные части видны в отказе. `msg-check --range` отказывает так же.
pub fn loosens(name: &str, from: &str, change: &Change, knob: &str, names: &[&str]) {
    let repo = base(&format!("{name}-hook"), from);
    let path = change.apply(&repo);
    for trailer in [None, Some("Dacc-Loosen:"), Some("Dacc-Loosen:   ")] {
        let run = commit(&repo, trailer, &[path]);
        assert_eq!(run.code, 4, "{trailer:?}: {}", run.output());
        let out = run.output();
        assert!(out.contains("loosening-unstated"), "{out}");
        assert!(out.contains(knob), "нет ручки «{knob}»: {out}");
        for named in names {
            assert!(out.contains(named), "нет «{named}»: {out}");
        }
    }
    let run = commit(&repo, Some("Dacc-Loosen: осознанное решение"), &[path]);
    assert_eq!(run.code, 0, "{}", run.output());

    let repo = base(&format!("{name}-range"), from);
    let before = repo.git(&["rev-parse", "HEAD"]).trim().to_owned();
    let path = change.apply(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", &message(None)]);
    let run = repo.tool(&["msg-check", "--range", &format!("{before}..HEAD")]);
    assert_eq!(run.code, 1, "{path}: {}", run.output());
    assert!(run.stderr.contains(knob), "{}", run.output());
}

/// Ужесточение принимается без трейлера.
pub fn tightens(name: &str, from: &str, change: &Change) {
    let repo = base(name, from);
    let path = change.apply(&repo);
    let run = commit(&repo, None, &[path]);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// `dacc.toml` базовых репозиториев: пол атак и, если `value` задан, ключ `key`.
pub fn toml_with(key: &str, value: Option<&str>) -> String {
    match value {
        Some(value) => format!("{FLOOR}{key} = \"{value}\"\n"),
        None => FLOOR.to_owned(),
    }
}

/// Коммит одного `dacc.toml` с настройкой `to` поверх базы с настройкой `from`: ослабление
/// отказывается без трейлера и принимается с причиной, ручка видна в отказе.
pub fn toml_loosens(name: &str, from: &str, to: &str, knob: &str) {
    let attempt = |suffix: &str, trailer| {
        let repo = started(&format!("{name}-{suffix}"), &[("dacc.toml", from)]);
        repo.write("dacc.toml", to);
        commit(&repo, trailer, &["dacc.toml"])
    };
    let bare = attempt("bare", None);
    assert_eq!(bare.code, 4, "{}", bare.output());
    assert!(
        bare.output().contains("loosening-unstated"),
        "{}",
        bare.output()
    );
    assert!(
        bare.output().contains(knob),
        "нет «{knob}»: {}",
        bare.output()
    );
    let stated = attempt("stated", Some("Dacc-Loosen: осознанное решение"));
    assert_eq!(stated.code, 0, "{}", stated.output());
}

/// Коммит одного `dacc.toml` с настройкой `to` поверх базы с настройкой `from` без трейлера: принят.
pub fn toml_tightens(name: &str, from: &str, to: &str) {
    let repo = started(name, &[("dacc.toml", from)]);
    repo.write("dacc.toml", to);
    let run = commit(&repo, None, &["dacc.toml"]);
    assert_eq!(run.code, 0, "{}", run.output());
}
