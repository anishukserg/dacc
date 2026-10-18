//! Служебные команды журнала (решение 15).
//!
//! ```text
//! cargo dacc journal hash [<revision>]
//! cargo dacc journal merge <base> <ours> <theirs>
//! cargo dacc journal import --work <w-slug> [--land <w-slug>[=<commit>]]… [--close-finished-slices] [--trailer <trailer>]…
//! cargo dacc journal void <journal.toml#N>… --reason <text> [--work <w-slug>] [--trailer <trailer>]…
//! ```
//!
//! `hash` печатает хэш дерева ревизии без каталога журнала — тот, к которому
//! привязано доказательство готовности. `import` восстанавливает прошлое по
//! подтверждению человека: `--land` называет приземляемые работы и коммиты,
//! импорт не угадывает (работа w-import-attestation). `void` чинит нарушенную
//! свёртку дописанной отменой события (работа w-journal-void).

use crate::{code, git, import, outcome, proof};
use std::ffi::OsString;
use std::path::Path;

/// `cargo dacc journal …`.
pub fn run(args: &[OsString]) -> u8 {
    // `--format json` команд-исходов не входит в позиционные аргументы
    // подкоманд с фиксированной формой (hash, merge — драйвер git).
    let plain = |tail: &[OsString]| {
        let mut tail = tail.to_vec();
        if let Some(at) = tail.iter().position(|arg| arg.to_str() == Some("--format")) {
            tail.drain(at..(at + 2).min(tail.len()));
        }
        tail
    };
    match args.first().and_then(|name| name.to_str()) {
        Some("hash") if plain(&args[1..]).len() <= 1 => {
            hash(plain(&args[1..]).first().and_then(|rev| rev.to_str()))
        }
        Some("import") => import::run_import(&args[1..]),
        Some("merge") => crate::journal_merge::run(&plain(&args[1..])),
        Some("void") => crate::journal_void::run(&args[1..]),
        _ => {
            // Использование — из таблицы команд: справка и отказ не расходятся.
            let usage = crate::commands::find("journal")
                .map_or_else(|| "journal".to_owned(), |command| command.usage_line());
            eprintln!("{usage}");
            outcome::refused(code::USAGE, &usage);
            2
        }
    }
}

fn hash(revision: Option<&str>) -> u8 {
    let repo = match git::Repo::discover(Path::new(".")) {
        Ok(repo) => repo,
        Err(problem) => {
            eprintln!("journal hash: {problem}");
            outcome::refused(problem.code, &problem.reason);
            return 2;
        }
    };
    let revision = revision.unwrap_or("HEAD");
    match proof::content_hash(&repo.root, &repo.config.journal_dir(), revision) {
        Some(hash) => {
            println!("{hash}");
            outcome::data("hash", crate::format::string(&hash));
            0
        }
        None => {
            eprintln!("journal hash: revision {revision} cannot be read");
            outcome::refused(
                code::REVISION_NOT_COMMIT,
                &format!("revision {revision} cannot be read"),
            );
            2
        }
    }
}
