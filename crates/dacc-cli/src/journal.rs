//! Служебные команды журнала (решение 15).
//!
//! ```text
//! cargo dacc journal hash [<revision>]
//! cargo dacc journal merge <base> <ours> <theirs>
//! cargo dacc journal import --work <w-slug> [--land <w-slug>[=<commit>]]… [--close-finished-slices] [--trailer <trailer>]…
//! ```
//!
//! `hash` печатает хэш дерева ревизии без каталога журнала — тот, к которому
//! привязано доказательство готовности. `import` восстанавливает прошлое по
//! подтверждению человека: `--land` называет приземляемые работы и коммиты,
//! импорт не угадывает (работа w-import-attestation).

use crate::{git, import, proof};
use std::ffi::OsString;
use std::path::Path;

/// `cargo dacc journal …`.
pub fn run(args: &[OsString]) -> u8 {
    match args.first().and_then(|name| name.to_str()) {
        Some("hash") if args.len() <= 2 => hash(args.get(1).and_then(|rev| rev.to_str())),
        Some("import") => import::run_import(&args[1..]),
        Some("merge") => crate::journal_merge::run(&args[1..]),
        _ => {
            eprintln!(
                "journal: hash [<revision>] | merge <base> <ours> <theirs> | import --work <w-slug> [--land <w-slug>[=<commit>]]… [--close-finished-slices]"
            );
            2
        }
    }
}

fn hash(revision: Option<&str>) -> u8 {
    let repo = match git::Repo::discover(Path::new(".")) {
        Ok(repo) => repo,
        Err(problem) => {
            eprintln!("journal hash: {problem}");
            return 2;
        }
    };
    let revision = revision.unwrap_or("HEAD");
    match proof::content_hash(&repo.root, &repo.config.journal_dir(), revision) {
        Some(hash) => {
            println!("{hash}");
            0
        }
        None => {
            eprintln!("journal hash: revision {revision} cannot be read");
            2
        }
    }
}
