//! Помощники сценариев `cargo dacc init` (ADR-2026-075, работа w-project-init): настоящий
//! временный проект на Rust, снимок его файлов и запуск команды без сети.

#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(
    clippy::arithmetic_side_effects,
    reason = "LINT-DEBT: 8 мест на 2026-12-15"
)]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 15 мест на 2026-12-15")]
#![expect(
    clippy::format_push_string,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::integer_division, reason = "LINT-DEBT: 5 мест на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::panic, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 22 места на 2026-12-15")]

use crate::common::{Run, TempRepo};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Окружение запусков: cargo не ходит в сеть, `cargo update` в конце `init` берёт индекс из кэша.
pub const OFFLINE: [(&str, &str); 1] = [("CARGO_NET_OFFLINE", "true")];

/// Манифест пакета без раздела `[workspace]`.
pub const PACKAGE: &str = "[package]\nname = \"proj\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

/// Корень репозитория DACC.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Настоящий проект: git, пакет с `src/lib.rs`, закрепление компилятора как у DACC и один коммит.
/// Закрепление нужно, чтобы компилятор дерева не зависел от места каталога сборки: без него вне
/// дерева DACC rustup выбрал бы тулчейн по умолчанию.
pub fn project(name: &str) -> TempRepo {
    project_with(name, Some(PACKAGE))
}

/// То же с заданным корневым манифестом; `None` — манифеста нет.
pub fn project_with(name: &str, manifest: Option<&str>) -> TempRepo {
    let repo = TempRepo::new(name);
    if let Some(text) = manifest {
        repo.write("Cargo.toml", text);
        repo.write("src/lib.rs", "pub fn one() -> u32 {\n    1\n}\n");
    }
    repo.write("README.md", "project\n");
    repo.write(".gitignore", "/target\n");
    fs::copy(
        repo_root().join("rust-toolchain.toml"),
        repo.path("rust-toolchain.toml"),
    )
    .expect("закрепление компилятора скопировано");
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "initial commit"]);
    repo
}

/// Таблица `[patch.crates-io]`: крейты DACC — крейты этого дерева. Сеть не нужна, и версия
/// инструмента может быть ещё не опубликована: выпуск публикуют после своего коммита.
pub fn patch_table() -> String {
    let root = repo_root().canonicalize().expect("корень репозитория");
    let mut text = String::from("\n[patch.crates-io]\n");
    for name in [
        "dacc",
        "dacc-access",
        "dacc-core",
        "dacc-derive",
        "dacc-journal",
        "dacc-knowledge",
        "dacc-rules",
        "dacc-rules-macro",
        "dacc-scan",
        "dacc-work",
    ] {
        text.push_str(&format!(
            "{name} = {{ path = \"{}\" }}\n",
            toml_basic(&root.join("crates").join(name).display().to_string())
        ));
    }
    text
}

/// Содержимое базовой строки TOML: `\` и `"` экранированы, чтобы любой путь чекаута остался
/// верной строкой.
fn toml_basic(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Текст файла проекта; тест падает, если файла нет.
pub fn read(repo: &TempRepo, path: &str) -> String {
    fs::read_to_string(repo.path(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// Запуск `cargo dacc init` с заданными словами.
pub fn init(repo: &TempRepo, words: &[&str]) -> Run {
    let mut args = vec!["init"];
    args.extend_from_slice(words);
    repo.tool_env(&args, &OFFLINE)
}

/// Снимок дерева: файлы и каталоги вне `.git` и `target`, с содержимым, и вывод `git status`.
#[derive(Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub entries: BTreeMap<String, String>,
    pub status: Option<String>,
}

pub fn snapshot(repo: &TempRepo) -> Snapshot {
    let mut entries = BTreeMap::new();
    walk(&repo.root, &repo.root, &mut entries);
    let status = repo
        .root
        .join(".git")
        .exists()
        .then(|| repo.git(&["status", "--porcelain", "--ignored=no"]));
    Snapshot { entries, status }
}

fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, String>) {
    for entry in fs::read_dir(dir).expect("каталог читается") {
        let entry = entry.expect("запись каталога");
        let path = entry.path();
        let name = path
            .strip_prefix(root)
            .expect("путь лежит внутри корня")
            .to_string_lossy()
            .into_owned();
        if name == ".git" || name == "target" {
            continue;
        }
        let kind = fs::symlink_metadata(&path).expect("метаданные").file_type();
        if kind.is_symlink() {
            let target = fs::read_link(&path).expect("ссылка");
            out.insert(name, format!("symlink -> {}", target.display()));
        } else if kind.is_dir() {
            out.insert(name.clone(), "dir".to_owned());
            walk(root, &path, out);
        } else {
            let bytes = fs::read(&path).expect("файл читается");
            out.insert(name, String::from_utf8_lossy(&bytes).into_owned());
        }
    }
}

/// Дерево не изменилось ни на байт: те же файлы и каталоги, пустой `git status`.
pub fn assert_untouched(repo: &TempRepo, before: &Snapshot, what: &str) {
    let after = snapshot(repo);
    assert_eq!(&after, before, "{what}: дерево изменилось");
    if let Some(status) = &after.status {
        assert!(
            status.trim().is_empty(),
            "{what}: git status не пуст:\n{status}"
        );
    }
}

/// `PATH` с каталогом, где лежит фальшивая программа `name` со скриптом `script`, впереди прочих
/// (за ним подставные инструменты калитки, потом PATH теста).
pub fn fake_program(repo: &TempRepo, name: &str, script: &str) -> String {
    let dir = repo.beside(&format!("fake-{name}"));
    fs::create_dir_all(&dir).expect("каталог фальшивой программы");
    let program = dir.join(name);
    fs::write(&program, format!("#!/bin/sh\n{script}\n")).expect("программа записана");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("права");
    repo.path_with(&dir)
}

/// Каталог с фальшивым `rustc`, который называет версию `version`; путь, годный для `PATH`.
/// Компилятор ниже минимума проверяется без установки старого тулчейна.
pub fn fake_rustc(repo: &TempRepo, version: &str) -> String {
    fake_program(
        repo,
        "rustc",
        &format!("echo 'rustc {version} (0123456789 2026-01-01)'"),
    )
}

/// Настоящий проект вне рабочего пространства DACC, чей `Cargo.lock` написал сам cargo до реестра:
/// записи `dacc-work` в нём нет, как у проекта, которому реестр ещё не нужен.
pub fn project_with_lock(name: &str) -> TempRepo {
    let repo = TempRepo::outside_the_workspace(name);
    repo.write("Cargo.toml", PACKAGE);
    repo.write("src/lib.rs", "pub fn one() -> u32 {\n    1\n}\n");
    repo.write(".gitignore", "/target\n");
    fs::copy(
        repo_root().join("rust-toolchain.toml"),
        repo.path("rust-toolchain.toml"),
    )
    .expect("закрепление компилятора скопировано");
    let path = repo.path_with_fake_tools().to_string_lossy().into_owned();
    let lock = shell(&repo, "cargo generate-lockfile --offline", &path);
    assert_eq!(lock.code, 0, "{}", lock.output());
    assert_eq!(
        locked_dacc_work(&repo),
        None,
        "в Cargo.lock образца уже есть запись dacc-work"
    );
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "initial commit"]);
    repo
}

/// Сегодняшняя дата UTC: год, месяц, день.
pub fn today() -> (i64, i64, i64) {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("часы")
        .as_secs();
    civil(i64::try_from(seconds / 86_400).expect("дни помещаются в i64"))
}

/// Дата по числу дней от 1970-01-01 (алгоритм Хиннанта).
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (year + i64::from(month <= 2), month, day)
}

/// Пути ответа `init` в машинном виде: созданные, изменённые и команда приземления.
pub struct Paths {
    pub created: Vec<String>,
    pub changed: Vec<String>,
    pub land: String,
}

pub fn paths_of(run: &Run) -> Paths {
    let outcome = crate::common::json::parse(run.stdout.lines().last().unwrap_or(""));
    let init = outcome.get("data").get("init");
    let column = |key: &str| -> Vec<String> {
        init.get(key)
            .list()
            .iter()
            .map(|item| item.text().to_owned())
            .collect()
    };
    Paths {
        created: column("created"),
        changed: column("changed"),
        land: init.get("land").text().to_owned(),
    }
}

/// Каталог с `cargo-dacc` — ссылкой на бинарь этих тестов: `cargo dacc …` из оболочки находит
/// подкоманду через `PATH`, как у человека с установленным инструментом. Возвращает значение
/// `PATH` с этим каталогом впереди; за ним подставной `cargo-deny` и PATH теста.
pub fn path_with_tool(repo: &TempRepo) -> String {
    let dir = repo.beside("tool-bin");
    fs::create_dir_all(&dir).expect("каталог инструмента");
    let link = dir.join("cargo-dacc");
    let _ = fs::remove_file(&link);
    std::os::unix::fs::symlink(crate::common::BIN, &link).expect("ссылка на инструмент");
    repo.path_with(&dir)
}

/// Переменные окружения теста, которые не должны утечь в сборку проекта: cargo выставляет их
/// процессу теста, а вложенный cargo с ними собирал бы чужой крейт.
const LEAKED: [&str; 10] = [
    "CARGO_CRATE_NAME",
    "CARGO_PRIMARY_PACKAGE",
    "CARGO_TARGET_TMPDIR",
    "CARGO_TARGET_DIR",
    "CARGO_MAKEFLAGS",
    "RUSTFLAGS",
    "RUSTDOCFLAGS",
    "RUSTC_WORKSPACE_WRAPPER",
    "RUSTUP_TOOLCHAIN",
    "RUSTUP_TOOLCHAIN_SOURCE",
];

/// Строка оболочки в корне проекта: ровно так человек вводит напечатанную команду. `path` —
/// значение `PATH` (`path_with_tool`), без сети.
pub fn shell(repo: &TempRepo, script: &str, path: &str) -> Run {
    let mut command = crate::common::clean("sh");
    for (key, _) in std::env::vars_os() {
        let name = key.to_string_lossy();
        if name.starts_with("CARGO_PKG_")
            || name.starts_with("CARGO_BIN_")
            || name.starts_with("CARGO_MANIFEST_")
            || name.starts_with("CARGO_ENCODED_")
            || name.starts_with("NEXTEST")
            || name.starts_with("__NEXTEST")
            || LEAKED.contains(&name.as_ref())
        {
            command.env_remove(key);
        }
    }
    let output = command
        .env("PATH", path)
        .env("CARGO_NET_OFFLINE", "true")
        // Пустое значение перекрывает и обёртку из .cargo/config.toml, если проект лежит в дереве.
        .env("RUSTC_WORKSPACE_WRAPPER", "")
        .current_dir(&repo.root)
        .args(["-c", script])
        .stdin(std::process::Stdio::null())
        .output()
        .expect("оболочка не запустилась");
    Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// Строка ответа `init`, которую он называет командой: начинается с `prefix` после отступа.
pub fn printed(run: &Run, prefix: &str) -> String {
    run.stdout
        .lines()
        .find(|line| line.starts_with("  ") && line.trim_start().starts_with(prefix))
        .unwrap_or_else(|| panic!("в ответе нет строки `{prefix}…`:\n{}", run.stdout))
        .trim()
        .to_owned()
}

/// Версия записи пакета `name` в `Cargo.lock` проекта; `None` — записи нет. Читается так же, как её
/// читает инструмент: по строкам, без разбора TOML.
pub fn locked_version(repo: &TempRepo, name: &str) -> Option<String> {
    let text = fs::read_to_string(repo.path("Cargo.lock")).ok()?;
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if line == format!("name = \"{name}\"") {
            let version = lines.next()?.strip_prefix("version = \"")?;
            return Some(version.trim_end_matches('"').to_owned());
        }
    }
    None
}

/// Версия записи `dacc-work` в `Cargo.lock` проекта: по ней инструмент судит версию дерева.
pub fn locked_dacc_work(repo: &TempRepo) -> Option<String> {
    locked_version(repo, "dacc-work")
}

/// Проект до `init` сценариев посадки: пакет с минимальной версией и лицензией, закрепление компилятора, политика
/// зависимостей DACC и `Cargo.lock`, который cargo написал до реестра.
pub fn landing_project(name: &str) -> (TempRepo, String) {
    // Приземление идёт через полный ярус калитки: он зовёт настоящий cargo-nextest.
    crate::common::tools::require_tool("cargo-nextest");
    let repo = TempRepo::outside_the_workspace(name);
    repo.write(
        "Cargo.toml",
        "[package]\nname = \"proj\"\nversion = \"0.1.0\"\nedition = \"2021\"\nrust-version = \"1.99.1\"\nlicense = \"Apache-2.0\"\n",
    );
    repo.write("src/lib.rs", "/// One.\npub fn one() -> u32 {\n    1\n}\n");
    repo.write(".gitignore", "/target\n");
    fs::copy(
        repo_root().join("rust-toolchain.toml"),
        repo.path("rust-toolchain.toml"),
    )
    .expect("закрепление компилятора");
    fs::copy(repo_root().join("deny.toml"), repo.path("deny.toml")).expect("политика зависимостей");
    let path = path_with_tool(&repo);
    let lock = shell(&repo, "cargo generate-lockfile --offline", &path);
    assert_eq!(lock.code, 0, "{}", lock.output());
    // Замена путей объявлена после lock: проект выбрал её, а lock ещё не знает.
    let manifest = fs::read_to_string(repo.path("Cargo.toml")).expect("манифест");
    repo.write("Cargo.toml", &format!("{manifest}{}", patch_table()));
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "-m", "initial commit"]);
    (repo, path)
}

pub fn ok(run: &Run, what: &str) {
    assert_eq!(run.code, 0, "{what}:\n{}", run.output());
}

/// Запись формы фасада: профиль допуска человека с правами приземлять.
pub fn admission(slug: &str, name: &str) -> String {
    format!(
        "use dacc::{{Identity, NonEmptyStr, Rights}};\n\n\
         dacc::admission!(\"{slug}\",\n\
         \x20   identity: Identity::Human {{\n\
         \x20       name: NonEmptyStr::new(\"{name}\"),\n\
         \x20   }},\n\
         \x20   rights: Rights {{\n\
         \x20       authorship: true,\n\
         \x20       landing: true,\n\
         \x20       irreversible: false,\n\
         \x20       loosen: false,\n\
         \x20   }};\n\
         );\n"
    )
}

/// Срез формы фасада, куда помещаются работы: потолок радиуса — Crate.
pub fn slice(slug: &str, rfc: &str) -> String {
    format!(
        "use dacc::{{BlastRadius, NonEmptyStr}};\n\n\
         dacc::slice!(\"{slug}\",\n\
         \x20   title: NonEmptyStr::new(\"Slice {slug}\"),\n\
         \x20   thrust: crate::thrust::t_adopt_dacc,\n\
         \x20   outcome: NonEmptyStr::new(\"The slice lands its work.\"),\n\
         \x20   specification: crate::rfc::{rfc},\n\
         \x20   max_radius: BlastRadius::Crate;\n\
         );\n"
    )
}

/// `cargo dacc work new` работы Toil в срезе `s-routine` с радиусом `radius`.
pub fn new_work(repo: &TempRepo, path: &str, slug: &str, radius: &str) -> Run {
    shell(
        repo,
        &format!("cargo dacc work new {slug} --slice s-routine --title 'Routine {slug}' --outcome 'The routine edit is done.' --taxon core --radius {radius} --origin toil --justification 'A routine edit.'"),
        path,
    )
}

/// Шаг 1: `init` и его приземление, затем хуки: проект на фасаде, реестр собирается.
pub fn init_and_hooks(repo: &TempRepo, path: &str) {
    let init = shell(repo, "cargo dacc init", path);
    ok(&init, "cargo dacc init");
    let land = printed(&init, "DACC_EXECUTOR=");
    ok(&shell(repo, &land, path), &land);
    // Хуки стоят, как у проекта, который завёл их сразу: коммит записи идёт через калитку.
    let hooks = printed(&init, "cargo dacc hooks install");
    ok(&shell(repo, &hooks, path), &hooks);
    let hooked = shell(
        repo,
        "cargo dacc commit -m '[CHORE](core): the hooks of the project' -m 'Dacc-Work: w-adopt-dacc' -- .githooks .gitattributes",
        path,
    );
    ok(&hooked, "commit of the hooks");
}

/// Шаг 2: работа Toil с радиусом Local садится вместе со срезом и профилями автора и проверяющего.
pub fn land_routine(repo: &TempRepo, path: &str, rfc: &str) {
    repo.write("doc/slice/s-routine.rs", &slice("s-routine", rfc));
    repo.write(
        "doc/admission/a-author.rs",
        &admission("a-author", "Author Person"),
    );
    repo.write(
        "doc/admission/a-reviewer.rs",
        &admission("a-reviewer", "Reviewer Person"),
    );
    ok(
        &new_work(repo, path, "w-routine", "local"),
        "work new w-routine",
    );
    let local = shell(
        repo,
        "DACC_EXECUTOR=a-owner cargo dacc work done w-routine -m '[CHORE](core): a routine edit and the profiles' --trailer 'Dacc-Loosen: two profiles are granted' -- doc/slice/s-routine.rs doc/work/w-routine.rs doc/work-new.tsv doc/admission/a-author.rs doc/admission/a-reviewer.rs",
        path,
    );
    ok(&local, "work done w-routine (Local)");
    assert!(
        local.verdict().starts_with("COMMIT OK "),
        "{}",
        local.output()
    );
}
