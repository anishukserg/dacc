//! Хуки git по решениям 8, 9, 13, 14 и 15.
//!
//! ```text
//! cargo dacc hook pre-commit
//! cargo dacc hook commit-msg <message>
//! cargo dacc hook pre-push <remote> <url>
//! cargo dacc hooks install
//! ```
//!
//! Файлы хуков pre-commit и commit-msg — однострочники в `.githooks/`,
//! вызывающие эти команды; вся их логика — здесь. pre-push быстрый (решение 83):
//! только вердикты `cargo dacc push-check` и ветки архива; `.githooks/pre-push`
//! самого репозитория DACC — sh и git без cargo, а эта подкоманда нужна проектам
//! с установленным инструментом.

mod pre_push;
pub(crate) mod tier;

pub(crate) use self::pre_push::export_commit;

use crate::platform::{make_executable, symlink};
use crate::{gate, git, layout, message, proof};
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::process::Stdio;

/// Хуки, которые пишет `hooks install`, и их вызов установленного инструмента.
const HOOKS: [(&str, &str); 3] = [
    ("pre-commit", "hook pre-commit"),
    ("commit-msg", "hook commit-msg \"$1\""),
    ("pre-push", "hook pre-push \"$@\""),
];

/// `cargo dacc hook <имя> …`.
pub fn run(args: &[OsString]) -> u8 {
    // Git вызывает хук с фиксированными аргументами; `--format json` команды
    // таблицы (исход последней строкой) не входит в их число и снимается.
    let mut args = args.to_vec();
    if let Some(at) = args.iter().position(|arg| arg.to_str() == Some("--format")) {
        args.drain(at..(at + 2).min(args.len()));
    }
    let args = &args[..];
    match args.first().and_then(|name| name.to_str()) {
        Some("pre-commit") if args.len() == 1 => pre_commit(),
        Some("commit-msg") if args.len() == 2 => message::run(&args[1..]),
        Some("pre-push") => pre_push::pre_push(
            args.get(1).and_then(|remote| remote.to_str()),
            args.get(2).and_then(|url| url.to_str()),
            io::stdin().lock(),
        ),
        _ => {
            let usage = "hook: pre-commit | commit-msg <file> | pre-push <remote> <url>";
            eprintln!("{usage}");
            crate::outcome::refused(crate::code::USAGE, usage);
            2
        }
    }
}

/// Маркер нашего хука: по нему установка отличает свой файл от чужого.
const HOOK_MARKER: &str = "DACC rules (decision 14)";

/// `cargo dacc hooks install [--force]`: ставит все хуки или не ставит ни
/// одного.
///
/// Чужой файл в каталоге хуков — отказ до первой записи. Частичная установка
/// выглядит успешной, а пропущенный commit-msg означает, что основание коммита
/// не проверяется вовсе: проект получает вид установленного DACC с
/// выключенной проверкой (работа 50). Свой хук узнаётся по маркеру и
/// переписывается, иначе обновление инструмента становится ручной работой.
/// Git направляется в каталог хуков репозитория.
pub fn install(args: &[OsString]) -> u8 {
    let force = match args {
        [command] if command.to_str() == Some("install") => false,
        [command, flag]
            if command.to_str() == Some("install") && flag.to_str() == Some("--force") =>
        {
            true
        }
        _ => {
            eprintln!("hooks: install [--force]");
            crate::outcome::refused(crate::code::USAGE, "hooks install [--force]");
            return 2;
        }
    };
    let repo = match git::Repo::discover(Path::new(".")) {
        Ok(repo) => repo,
        Err(problem) => {
            eprintln!("hooks install: {problem}");
            crate::outcome::refused(problem.code, &problem.reason);
            return 2;
        }
    };
    let dir = repo.root.join(layout::HOOKS_DIR);
    let ours = |path: &Path| fs::read_to_string(path).is_ok_and(|text| text.contains(HOOK_MARKER));
    let foreign: Vec<&str> = HOOKS
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| {
            let path = dir.join(name);
            path.exists() && !ours(&path)
        })
        .collect();
    if !foreign.is_empty() && !force {
        for name in &foreign {
            eprintln!(
                "hooks install: {}/{name} is not written by dacc — nothing is installed",
                layout::HOOKS_DIR
            );
        }
        eprintln!(
            "hooks install: replace it with --force, or keep it and call `cargo dacc hook <name>` from it; a project check of the subject goes into `message_command` of dacc.toml"
        );
        crate::outcome::refused(
            crate::code::HOOK_FOREIGN,
            &format!("not written by dacc: {}", foreign.join(", ")),
        );
        return 1;
    }
    for (name, call) in HOOKS {
        let path = dir.join(name);
        let existed = path.exists();
        let text = format!(
            "#!/bin/sh\n# {HOOK_MARKER}: the hook calls the installed cargo dacc.\nexport RUSTUP_AUTO_INSTALL=0\nexec cargo dacc {call}\n"
        );
        let written = fs::create_dir_all(&dir)
            .and_then(|()| fs::write(&path, text))
            .and_then(|()| make_executable(&path));
        if let Err(error) = written {
            eprintln!("hook {name} not written: {error}");
            crate::outcome::failed(
                crate::code::HOOK_NOT_WRITTEN,
                &format!("hook {name} not written: {error}"),
            );
            return 2;
        }
        let what = if existed { "updated" } else { "written" };
        println!("hook {name}: {what}");
        crate::outcome::changed(&format!("{}/{name}", layout::HOOKS_DIR));
    }
    if !git::succeeds(&repo.root, &["config", "core.hooksPath", layout::HOOKS_DIR]) {
        eprintln!("core.hooksPath is not set");
        crate::outcome::failed(crate::code::HOOK_NOT_WRITTEN, "core.hooksPath is not set");
        return 2;
    }
    println!("core.hooksPath = {}", layout::HOOKS_DIR);
    crate::attributes::ensure(&repo)
}

/// pre-commit: калитка на дереве коммита, а не на рабочем дереве. При частичном
/// коммите это разные деревья, и проверка рабочего подтвердила бы не то, что
/// уходит в историю.
///
/// Доказательство (решение 15): после полной калитки для хэша дерева коммита
/// без журнала сохраняется доказательство. Если оно уже есть, дерево без
/// журнала не изменилось, и калитка проверяет только журнал.
///
/// Ярус (ADR-2026-077): коммит записей реестра идёт ярусом записей (`tier`), и
/// его доказательство лежит в отдельном файле (`proof::record_records`), которого
/// прежняя версия инструмента не читает. Такое доказательство принимает только
/// ярус записей: приземление, коммит с флагом `--commit-tier` и любой коммит
/// обычного яруса проходят свой ярус по-настоящему, а обычное доказательство
/// принимают все.
fn pre_commit() -> u8 {
    let repo = match git::Repo::discover(Path::new(".")) {
        Ok(repo) => repo,
        Err(problem) => {
            eprintln!("pre-commit: {problem}");
            return 2;
        }
    };
    let work = repo.git_dir.join(layout::COMMIT_TREE_DIR);
    let tree = work.join("tree");
    // Замок выгрузки — от стирания каталога до конца калитки: второй хук в этом
    // каталоге git не подменит файлы, на которых идут шаги (работа
    // w-gate-export-lock). Замок сборки калитка берёт сама, позже.
    let export = match gate::ExportLock::acquire(&repo) {
        Ok(export) => export,
        Err(problem) => {
            eprintln!("pre-commit: {problem}");
            crate::outcome::failed(crate::code::LOCK_NOT_ACQUIRED, &problem);
            return 2;
        }
    };
    if let Err(problem) = export_index(&repo.root, &work.join("stage"), &tree, &export) {
        eprintln!("pre-commit: {problem}");
        return 2;
    }
    // Дерево индекса — коммит, который создаётся; по нему хэш без журнала и
    // разность путей против HEAD.
    let index_tree = git::read(&repo.root, &["write-tree"]);
    let hash = index_tree
        .as_deref()
        .and_then(|tree| proof::content_hash(&repo.root, &repo.config.journal_dir(), tree));
    let tier = tier::choose(&repo, index_tree.as_deref());
    println!("{}", tier.line());
    let proven = hash
        .as_deref()
        .and_then(|hash| proof::accepted(&repo.common_dir, hash, tier.is_records()));
    if let (Some(hash), Some(verdict)) = (&hash, &proven) {
        println!(
            "pre-commit: the tree without the journal is already checked ({}: {verdict}) — checking the journal",
            hash.get(..12).unwrap_or(hash)
        );
    }
    let (code, verdict, structured) = run_gate(
        &repo,
        &tree,
        proven.is_some(),
        tier.is_records(),
        hash.as_deref(),
    );
    drop(export);
    if code != 0 {
        // Исход хука при `--format json`: шаг и код отказа калитки.
        if let Some((step, named)) = verdict.as_deref().and_then(crate::cause::gate_fail) {
            crate::outcome::failed(named.unwrap_or(crate::code::STEP_FAILED), &step);
        }
        return code;
    }
    // Постусловие: тесты калитки не повредили индекс коммита. Породивший отказ:
    // переменные хука направили запись временного репозитория в этот индекс, и
    // коммит упал на построении дерева уже после зелёных проверок.
    if !git::succeeds(&repo.root, &["write-tree"]) {
        eprintln!("pre-commit: the commit index is damaged after the gate — no commit is created");
        return 1;
    }
    if proven.is_none() {
        match (hash, verdict) {
            (Some(hash), Some(verdict)) => {
                // Ярус записей пишет своё доказательство в отдельный файл; ярус
                // коммита и откат калитки с яруса записей на ярус коммита пишут
                // обычное.
                let records = tier.is_records() && tier::ran_records(structured.as_deref());
                let written = if records {
                    proof::record_records(&repo.common_dir, &hash, &verdict, structured.as_deref())
                } else {
                    proof::record(&repo.common_dir, &hash, &verdict, structured.as_deref())
                };
                if let Err(error) = written {
                    eprintln!("pre-commit: proof not written: {error}");
                }
            }
            _ => eprintln!("pre-commit: no tree hash or no verdict — proof not written"),
        }
    }
    0
}

/// Выгружает индекс коммита в `tree` через промежуточный `stage`.
/// GIT_INDEX_FILE, выставленный git для хука, указывает на индекс коммита (при
/// `commit --only` — временный), поэтому выгружается ровно дерево коммита.
/// Каталоги выгрузки общие для процессов каталога git: ссылка на замок
/// выгрузки — доказательство, что он взят.
fn export_index(
    root: &Path,
    stage: &Path,
    tree: &Path,
    _held: &gate::ExportLock,
) -> Result<(), String> {
    let _ = fs::remove_dir_all(stage);
    fs::create_dir_all(stage)
        .and_then(|()| fs::create_dir_all(tree))
        .map_err(|error| format!("export directories not created: {error}"))?;
    let prefix = format!("--prefix={}/", stage.display());
    if !git::succeeds(root, &["checkout-index", "--all", &prefix]) {
        return Err("git checkout-index did not export the commit index".to_owned());
    }
    sync(stage, tree).map_err(|error| format!("commit tree not exported: {error}"))?;
    let _ = fs::remove_dir_all(stage);
    Ok(())
}

/// Приводит `dst` к содержимому `src`. Совпадающие файлы не перезаписываются:
/// время изменения сохраняется, и сборка дерева коммита остаётся
/// инкрементальной.
fn sync(src: &Path, dst: &Path) -> io::Result<()> {
    for entry in fs::read_dir(dst)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let same_kind = fs::symlink_metadata(src.join(entry.file_name()))
            .map(|theirs| {
                let theirs = theirs.file_type();
                theirs.is_dir() == kind.is_dir() && theirs.is_symlink() == kind.is_symlink()
            })
            .unwrap_or(false);
        if !same_kind {
            if kind.is_dir() {
                fs::remove_dir_all(entry.path())?;
            } else {
                fs::remove_file(entry.path())?;
            }
        }
    }
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = dst.join(entry.file_name());
        if kind.is_dir() {
            fs::create_dir_all(&target)?;
            sync(&entry.path(), &target)?;
        } else if kind.is_symlink() {
            let link = fs::read_link(entry.path())?;
            if fs::read_link(&target).ok().as_deref() != Some(link.as_path()) {
                let _ = fs::remove_file(&target);
                symlink(&link, &target)?;
            }
        } else {
            copy_if_changed(&entry.path(), &target)?;
        }
    }
    Ok(())
}

/// Копирует файл, если содержимое или права отличаются.
fn copy_if_changed(src: &Path, dst: &Path) -> io::Result<()> {
    let ours = fs::metadata(src)?;
    if let Ok(theirs) = fs::metadata(dst) {
        if theirs.len() == ours.len()
            && theirs.permissions() == ours.permissions()
            && fs::read(dst)? == fs::read(src)?
        {
            return Ok(());
        }
    }
    fs::copy(src, dst).map(|_| ())
}

/// Результат калитки хука: код, вердикт прозой и структурный вердикт в JSON
/// (решение 22).
type GateRun = (u8, Option<String>, Option<String>);

/// Калитка из дерева коммита, если в нём есть сам инструмент: изменение правил
/// проверяется изменёнными правилами. Иначе — калитка этого инструмента.
/// Возвращает код, строку вердикта и структурный вердикт в JSON (решение 22).
fn run_gate(
    repo: &git::Repo,
    tree: &Path,
    journal_only: bool,
    records_tier: bool,
    hash: Option<&str>,
) -> GateRun {
    let mut args = vec![OsString::from("--repo"), repo.root.clone().into_os_string()];
    if journal_only {
        args.push(OsString::from("--journal-only"));
    } else if records_tier {
        // Просьба о ярусе записей: калитка исполнит его, если может, иначе
        // назовёт причину и пойдёт ярусом коммита (ADR-2026-077).
        args.push(OsString::from("--records-tier"));
    }
    // Хэш дерева без журнала создаваемого коммита: по нему калитка сверяет
    // приземления `self`, которые вносит этот коммит (ADR-2026-063).
    // Только дереву с приземлением `self`: калитка более старого инструмента в
    // дереве этого аргумента не знает.
    let journal = fs::read_to_string(tree.join(repo.config.journal_file())).unwrap_or_default();
    if let Some(hash) = hash.filter(|_| journal.contains("commit = \"self\"")) {
        args.extend([OsString::from("--content-hash"), OsString::from(hash)]);
    }
    args.push(tree.as_os_str().to_owned());
    // Ярус коммита (решение 33): хук pre-commit исполняет только дешёвые шаги
    // без `--full` — доказательство не несёт msrv, коммит дешёвый. Полный ярус
    // исполняет work land при приземлении работы.
    if !tree.join(layout::TOOL_MANIFEST).is_file() {
        let (code, verdict, structured) = gate::run_for_proof(&args, true);
        let json = structured.map(|verdict| verdict.json());
        return (code, Some(verdict), json);
    }
    // Внешняя калитка: структуру берём из машинного вывода `--format json`.
    args.push(OsString::from("--format"));
    args.push(OsString::from("json"));
    let mut command = gate::cargo_command(tree, &repo.root.join(layout::GATE_TOOL_TARGET));
    command
        .args(["run", "--quiet", "--locked", "--manifest-path"])
        .arg(tree.join(layout::MANIFEST))
        .args(["-p", layout::TOOL_PACKAGE, "--", "gate"])
        .args(&args)
        .stdout(Stdio::piped());
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            eprintln!("pre-commit: cargo did not start: {error}");
            return (2, None, None);
        }
    };
    // Вывод калитки передаётся дальше как есть; строка GATE — вердикт прозой,
    // строка с JSON — структурный вердикт, из которого выводится проза человеку.
    let mut verdict = None;
    let mut structured = None;
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if line.starts_with("{\"ok\"") {
                structured = Some(line.clone());
                let prose = crate::hook_verdict::prose_from_json(&line);
                if let Some(fix) = crate::hook_verdict::fix_line(&prose) {
                    println!("{fix}");
                }
                verdict = Some(prose.clone());
                println!("{prose}");
            } else {
                println!("{line}");
                if line.starts_with("GATE ") {
                    verdict = Some(line);
                }
            }
        }
    }
    let code = child
        .wait()
        .ok()
        .and_then(|status| status.code())
        .and_then(|code| u8::try_from(code).ok())
        .unwrap_or(1);
    (code, verdict, structured)
}
