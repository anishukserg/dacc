//! `cargo dacc init` — старт проекта (ADR-2026-075, работа w-project-init):
//!
//! ```text
//! cargo dacc init [--doc <directory>] [--dry-run] [--format json]
//! ```
//!
//! Команда заводит реестр в дереве git, которое ещё не ведётся по DACC: крейт реестра на одном
//! фасаде `dacc` — член рабочего пространства продукта (корневой манифест правится построчно, см.
//! [`manifest`]), `dacc.toml`, директивы агентов, черновики решения, спецификации, направления,
//! среза и первой работы, профиль допуска владельца. Все отказы идут до первой записи и не оставляют
//! в дереве ни одного изменения; запись, оборвавшаяся посередине, откатывается. `--dry-run` называет
//! те же пути и ничего не пишет. После записи `cargo update --workspace` вносит зависимости реестра в
//! `Cargo.lock`: калитка собирает с `--locked`, и без этого первая же калитка отказала бы. Отказ
//! обновления — замечание, а не отказ команды: файлы уже записаны.
//!
//! Ответ называет созданные пути деревом и команду приземления первой работы, затем
//! `cargo dacc hooks install`.

mod answer;
mod checks;
mod files;
mod manifest;

use crate::access::directives;
use crate::code;
use crate::config::Config;
use crate::format::{self, Format};
use crate::gate::tree_command;
use crate::layout;
use crate::work::{refused, usage, Refusal};
use answer::Done;
use checks::Facts;
use dacc_journal::time;
use files::Inputs;
use manifest::Planned;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

/// Аргументы команды.
struct Args {
    doc: String,
    dry_run: bool,
}

/// Имя каталога реестра по умолчанию.
const DEFAULT_DOC: &str = "doc";

/// Файл `Cargo.lock` в корне дерева.
const LOCK: &str = "Cargo.lock";

/// `cargo dacc init`.
pub fn run(args: &[OsString]) -> u8 {
    let format = format::scan(args);
    match Args::parse(args).and_then(|args| init(&args)) {
        Ok(()) => 0,
        Err(refusal) if format == Format::Json => crate::access::finish_json(format, Err(refusal)),
        Err(refusal) => {
            crate::outcome::refused(refusal.code(), refusal.reason());
            print!(
                "{}",
                crate::render::Report::new("INIT REFUSED", refusal.code(), refusal.reason()).text()
            );
            refusal.exit_code()
        }
    }
}

impl Args {
    fn parse(args: &[OsString]) -> Result<Args, Refusal> {
        let mut doc = DEFAULT_DOC.to_owned();
        let mut dry_run = false;
        let mut words = args.iter().map(|arg| arg.to_string_lossy().into_owned());
        while let Some(word) = words.next() {
            match word.as_str() {
                "--doc" => {
                    let value = words.next().ok_or_else(|| {
                        usage(
                            code::FLAG_NEEDS_VALUE,
                            "--doc needs the name of a directory",
                        )
                    })?;
                    doc = valid_doc(&value)?;
                }
                "--dry-run" => dry_run = true,
                "--format" => {
                    let value = words.next().ok_or_else(|| {
                        usage(code::FORMAT_CHOICE, "--format needs `json` or `text`")
                    })?;
                    format::parse(&value).map_err(|problem| usage(code::FORMAT_CHOICE, problem))?;
                }
                other => {
                    return Err(usage(
                        code::UNKNOWN_ARGUMENT,
                        format!(
                            "unknown argument {other}; {}",
                            crate::work::usage_of("init")
                        ),
                    ))
                }
            }
        }
        Ok(Args { doc, dry_run })
    }
}

/// Каталог реестра: путь внутри репозитория из простых имён. Он попадает в `dacc.toml` и в
/// `members`, и знак кавычки или пробел в нём сломал бы оба.
fn valid_doc(value: &str) -> Result<String, Refusal> {
    let path = value.trim_end_matches('/');
    let simple = |part: &str| {
        !part.is_empty()
            && part != "."
            && part != ".."
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    };
    if path.is_empty() || path.starts_with('/') || !path.split('/').all(simple) {
        return Err(usage(
            code::USAGE,
            format!("--doc takes a relative directory of letters, digits, `-`, `_` and `.`, not `{value}`"),
        ));
    }
    Ok(path.to_owned())
}

/// Сегодняшняя дата по часам журнала: год, месяц, день.
fn today() -> (u32, u32, u32) {
    let now = time::now();
    let part = |range: std::ops::Range<usize>| now.get(range).and_then(|text| text.parse().ok());
    (
        part(0..4).unwrap_or(1970),
        part(5..7).unwrap_or(1),
        part(8..10).unwrap_or(1),
    )
}

/// Файлы записи по порядку: путь от корня и текст.
fn contents(doc: &str, input: &Inputs<'_>) -> Vec<(String, String)> {
    let ids = input.ids();
    let in_doc = |name: &str| format!("{doc}/{name}");
    vec![
        (layout::CONFIG.to_owned(), files::dacc_toml(input)),
        ("AGENTS.md".to_owned(), directives(&Config::default())),
        (in_doc("Cargo.toml"), files::cargo_toml(input)),
        (in_doc("build.rs"), files::build_rs()),
        (in_doc("lib.rs"), files::lib_rs()),
        (in_doc("taxonomy.rs"), files::taxonomy_rs()),
        (in_doc(&format!("adr/{}.rs", ids.adr)), files::adr(input)),
        (in_doc(&format!("rfc/{}.rs", ids.rfc)), files::rfc(input)),
        (
            in_doc(&format!("thrust/{}.rs", files::THRUST)),
            files::thrust(),
        ),
        (
            in_doc(&format!("slice/{}.rs", files::SLICE)),
            files::slice(input),
        ),
        (
            in_doc(&format!("work/{}.rs", files::WORK)),
            files::work(input),
        ),
        (
            in_doc(&format!("admission/{}.rs", files::PROFILE)),
            files::admission(input),
        ),
    ]
}

/// Замечания о том, что полный ярус калитки при приземлении требует от проекта, а init не пишет:
/// закрепление `rust-version` в корневом манифесте и политику зависимостей `deny.toml`.
fn landing_needs(root: &Path, manifest: &str) -> Vec<String> {
    let mut missing = Vec::new();
    let has_version = manifest
        .lines()
        .any(|line| line.trim_start().starts_with("rust-version = \""));
    if !has_version {
        missing.push(format!("rust-version in {}", layout::MANIFEST));
    }
    if !root.join(layout::DENY_POLICY).is_file() {
        missing.push(layout::DENY_POLICY.to_owned());
    }
    if missing.is_empty() {
        return Vec::new();
    }
    let mut note = format!(
        "the landing runs the full gate tier, which needs {}; init does not write {}",
        missing.join(" and "),
        if missing.len() == 1 { "it" } else { "them" }
    );
    if !root.join(layout::DENY_POLICY).is_file() {
        // `deny.toml` — файл правил качества (работа w-rules-protection): появившись после
        // первого коммита, он правка защищённого файла.
        note.push_str(&format!(
            "; adding {} after the first commit is a loosening (a `Dacc-Loosen` trailer, and the landing needs the loosen right)",
            layout::DENY_POLICY
        ));
    }
    vec![note]
}

fn init(args: &Args) -> Result<(), Refusal> {
    let root = checks::tree_root()?;
    let facts = checks::preflight(&root, &args.doc)?;
    // Версия фасада — версия инструмента из единственного источника (`version::tool_version`).
    let tool = crate::version::tool_version();
    let input = Inputs {
        doc: &args.doc,
        author: &facts.author,
        date: today(),
        head: &facts.head,
        version: &tool,
    };
    let writes = contents(&args.doc, &input);
    let mut done = summary(&root, &args.doc, &facts, &writes, args.dry_run);
    if !args.dry_run {
        write_all(&root, &facts, &writes)?;
        if let Err(reason) = refresh_lock(&root) {
            done.drop_lock(&root);
            done.notes.push(format!(
                "{LOCK} is not refreshed ({reason}): run cargo update --workspace before the gate, and name {LOCK} among the paths of the landing"
            ));
        }
    }
    print!("{}", done.text());
    crate::outcome::data("init", done.json());
    crate::outcome::next(&done.land);
    if !args.dry_run {
        for path in done.created.iter().chain(&done.changed) {
            crate::outcome::changed(path);
        }
    }
    println!("INIT OK{}", if args.dry_run { " (dry run)" } else { "" });
    Ok(())
}

/// Что создано и изменено, по плану: одинаково для запуска и для `--dry-run`.
fn summary(
    root: &Path,
    doc: &str,
    facts: &Facts,
    writes: &[(String, String)],
    dry_run: bool,
) -> Done {
    let mut created: Vec<String> = Vec::new();
    let mut changed: Vec<String> = Vec::new();
    match &facts.planned {
        Planned::Created(_) => created.push(layout::MANIFEST.to_owned()),
        Planned::Edited(_) => changed.push(layout::MANIFEST.to_owned()),
        Planned::Unchanged => {}
    }
    created.extend(writes.iter().map(|(path, _)| path.clone()));
    // Зависимости реестра попадают в `Cargo.lock` при записи; запуск без записи называет его так же.
    if root.join(LOCK).exists() {
        changed.push(LOCK.to_owned());
    } else {
        created.push(LOCK.to_owned());
    }
    created.sort();
    let paths = landing_paths(root, doc, &created, &changed);
    let manifest = facts.manifest_before.as_deref().unwrap_or_default();
    Done {
        doc: doc.to_owned(),
        dry_run,
        created,
        changed,
        land: answer::land_command("[CHORE](core): start the project registry", &paths),
        notes: landing_needs(root, manifest),
    }
}

/// Пути приземления: корневой манифест, `Cargo.lock`, если git его не игнорирует, `dacc.toml`,
/// директивы и каталог реестра.
fn landing_paths(root: &Path, doc: &str, created: &[String], changed: &[String]) -> Vec<String> {
    let mut paths = vec![layout::MANIFEST.to_owned()];
    let lock_listed = created.iter().chain(changed).any(|path| path == LOCK)
        && !crate::git::succeeds(root, &["check-ignore", "-q", LOCK]);
    if lock_listed {
        paths.push(LOCK.to_owned());
    }
    paths.extend([
        layout::CONFIG.to_owned(),
        "AGENTS.md".to_owned(),
        doc.to_owned(),
    ]);
    paths
}

impl Done {
    /// `Cargo.lock` не обновлён: он больше не среди созданных и изменённых. В команде приземления
    /// он остаётся, если файл уже был: его обновят вручную по замечанию.
    fn drop_lock(&mut self, root: &Path) {
        self.created.retain(|path| path != LOCK);
        self.changed.retain(|path| path != LOCK);
        if !root.join(LOCK).exists() {
            self.land = self.land.replace(&format!(" {LOCK}"), "");
        }
    }
}

/// Записанное: пути для отката, если запись оборвётся.
struct Undo {
    /// Верхние созданные каталоги: их удаление уносит всё, что в них записано.
    dirs: Vec<PathBuf>,
    files: Vec<PathBuf>,
    /// Корневой манифест: путь и его прежний текст. `None` — манифеста не было; откат удаляет
    /// файл, только если его создала сама запись, а не лежавшую на этом месте ссылку.
    manifest: Option<(PathBuf, Option<String>)>,
}

impl Undo {
    fn roll_back(&self) {
        for file in self.files.iter().rev() {
            let _ = fs::remove_file(file);
        }
        for dir in self.dirs.iter().rev() {
            let _ = fs::remove_dir_all(dir);
        }
        if let Some((path, before)) = &self.manifest {
            match before {
                Some(text) => {
                    let _ = fs::write(path, text);
                }
                None => {
                    let _ = fs::remove_file(path);
                }
            }
        }
    }
}

fn not_written(path: &Path, error: &std::io::Error) -> Refusal {
    refused(
        code::INIT_NOT_WRITTEN,
        format!(
            "{} not written: {error}; nothing is left in the tree",
            path.display()
        ),
    )
}

/// Запись всех файлов и корневого манифеста; оборвавшаяся запись откатывается целиком.
fn write_all(root: &Path, facts: &Facts, writes: &[(String, String)]) -> Result<(), Refusal> {
    let mut undo = Undo {
        dirs: Vec::new(),
        files: Vec::new(),
        manifest: None,
    };
    let outcome = write_into(root, facts, writes, &mut undo);
    if outcome.is_err() {
        undo.roll_back();
    }
    outcome
}

fn write_into(
    root: &Path,
    facts: &Facts,
    writes: &[(String, String)],
    undo: &mut Undo,
) -> Result<(), Refusal> {
    for (relative, text) in writes {
        let path = root.join(relative);
        if let Some(parent) = path.parent() {
            let top = parent
                .ancestors()
                .take_while(|dir| !dir.exists())
                .last()
                .map(Path::to_path_buf);
            fs::create_dir_all(parent).map_err(|error| not_written(parent, &error))?;
            undo.dirs.extend(top);
        }
        fs::write(&path, text).map_err(|error| not_written(&path, &error))?;
        undo.files.push(path);
    }
    let manifest = root.join(layout::MANIFEST);
    let text = match &facts.planned {
        Planned::Created(text) | Planned::Edited(text) => text,
        Planned::Unchanged => return Ok(()),
    };
    // Откат вернёт прежний текст; созданный файл он удалит, только если на его месте ничего не было
    // (ссылка в пустоту — чужое, а не созданное нами).
    let occupied = fs::symlink_metadata(&manifest).is_ok();
    if facts.manifest_before.is_some() || !occupied {
        undo.manifest = Some((manifest.clone(), facts.manifest_before.clone()));
    }
    fs::write(&manifest, text).map_err(|error| not_written(&manifest, &error))
}

/// `cargo update --workspace`: зависимости реестра входят в `Cargo.lock`, прочие записи остаются.
/// Ошибка — последняя содержательная строка вывода cargo.
fn refresh_lock(root: &Path) -> Result<(), String> {
    let output = tree_command("cargo", root)
        .env("RUSTUP_AUTO_INSTALL", "0")
        .args(["update", "--workspace"])
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        return Ok(());
    }
    let text = String::from_utf8_lossy(&output.stderr);
    let reason = text
        .lines()
        .rev()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("cargo update failed");
    Err(reason.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `--doc`: относительный каталог из простых имён; остальное — отказ с названным значением.
    #[test]
    fn the_registry_directory_is_a_simple_relative_path() {
        assert_eq!(valid_doc("docs").unwrap(), "docs");
        assert_eq!(valid_doc("tools/registry/").unwrap(), "tools/registry");
        for bad in [
            "", "/abs", "../up", "a/../b", "a b", "a\"b", ".", "a//b", "a/./b",
        ] {
            assert!(valid_doc(bad).is_err(), "{bad}");
        }
    }

    /// Дата из часов журнала.
    #[test]
    fn today_reads_the_date_of_the_journal_clock() {
        let (year, month, day) = today();
        assert!(year >= 2026 && (1..=12).contains(&month) && (1..=31).contains(&day));
    }
}
