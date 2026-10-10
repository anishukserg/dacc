//! Приземление работы одним коммитом (ADR-2026-063):
//!
//! ```text
//! cargo dacc work done <w-slug> (-m <text>… | -F <file>) [--red-before <subject>]
//!     [--mutation-proof <subject>] [--anti-vacuum <subject>] [--trailer <trailer>]…
//!     [--format json|text] [-- <paths>]
//! ```
//!
//! Команда заменяет пару `commit` и `work land`. Дерево будущего коммита —
//! HEAD с путями из рабочего дерева — собирается во временном индексе и
//! оформляется висячим коммитом (ссылки не двигаются, хуки не запускаются).
//! Дальше все проверки приземления идут по этому коммиту ровно теми же
//! функциями, что в `work land`: сообщение и основание, права профиля,
//! ослабление храповика относительно HEAD, RedBefore на родителе (HEAD),
//! полный ярус калитки на выгруженном дереве. Прошла калитка — под локом
//! журнала дописываются started (если его нет), gate и landed с
//! `commit = "self"` и `tree` — хэшем дерева без журнала, и создаётся один
//! git-коммит с содержанием и журналом. Доказательство полного яруса
//! записывается для этого хэша, поэтому хук pre-commit второй раз содержание не
//! проверяет, а сверяет только журнал. Захват работы снимается.
//!
//! Любой отказ до коммита не оставляет следов: журнал не тронут, индекс чист,
//! коммита нет. Последняя строка — `COMMIT OK <sha>` или `WORK REFUSED: <reason>`.

use crate::code;
use crate::commit::paths::{default_paths, nested_repository};
use crate::work::{refused, usage, work_number, Refusal};
use crate::work_land::{
    ensure_landable, full_gate_run, landing_events, proof_flag, resolve_proofs, structured,
};
use crate::{git, land_rights, layout, message, proof};
use dacc_journal::{Proof, SELF_COMMIT};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;

/// Разобранные аргументы команды.
struct Args {
    message: Message,
    proofs: Vec<Proof>,
    /// Пути после `--`; пусто — набор по умолчанию.
    paths: Vec<OsString>,
}

/// Откуда берётся сообщение коммита.
enum Message {
    Inline(Vec<String>),
    File(PathBuf),
}

impl Args {
    fn parse(flags: &[&str]) -> Result<Args, Refusal> {
        let (mut inline, mut file, mut proofs) = (Vec::new(), None, Vec::new());
        let mut words = flags.iter();
        let mut paths = Vec::new();
        while let Some(&flag) = words.next() {
            if flag == "--" {
                paths = words.by_ref().map(OsString::from).collect();
                break;
            }
            let value = words
                .next()
                .copied()
                .ok_or_else(|| usage(code::FLAG_NEEDS_VALUE, format!("{flag} needs a value")))?;
            match flag {
                "-m" => inline.push(value.to_owned()),
                "-F" => file = Some(std::path::absolute(value).unwrap_or_else(|_| value.into())),
                "--red-before" | "--mutation-proof" | "--anti-vacuum" => {
                    proof_flag(&mut proofs, flag, value)?;
                }
                other => {
                    return Err(usage(
                        code::UNKNOWN_ARGUMENT,
                        format!("unknown argument {other}; paths are listed after --"),
                    ))
                }
            }
        }
        let message =
            match (file, inline.is_empty()) {
                (Some(_), false) => return Err(usage(
                    code::USAGE,
                    "-m and -F are alternatives: pass the message once, as a file or as -m parts",
                )),
                (Some(path), true) => Message::File(path),
                (None, false) => Message::Inline(inline),
                (None, true) => {
                    return Err(usage(
                        code::MESSAGE_FILE_REQUIRED,
                        "-F <readable message file> or -m <message> is required",
                    ))
                }
            };
        Ok(Args {
            message,
            proofs,
            paths,
        })
    }

    fn text(&self) -> Result<String, Refusal> {
        match &self.message {
            Message::Inline(parts) => Ok(format!("{}\n", parts.join("\n\n"))),
            Message::File(path) => fs::read_to_string(path).map_err(|_| {
                usage(
                    code::MESSAGE_FILE_REQUIRED,
                    "-F <readable message file> or -m <message> is required",
                )
            }),
        }
    }
}

/// `cargo dacc work done`.
pub(crate) fn done(id: &str, flags: &[&str], trailers: &[String]) -> Result<u8, Refusal> {
    let mut args = Args::parse(flags)?;
    let context = crate::work::Context::open_for_write()?;
    let repo = &context.repo;
    let root = repo.root.as_path();
    let number = work_number(id)?;
    let work = context.own_work(id)?;
    let stage = ensure_landable(&context, id, &number, &work)?;
    let text = with_trailers(&args.text()?, id, trailers)?;
    let paths = content_paths(&context, id, &args.paths)?;

    // Дерево и висячий коммит будущего коммита работы; сообщение проверено
    // тем же правилом, что и хук commit-msg по индексу.
    let message_file = repo.git_dir.join(layout::DONE_MESSAGE);
    fs::write(&message_file, &text).map_err(|error| {
        usage(
            code::COMMIT_MESSAGE_NOT_WRITTEN,
            format!("commit message not written: {error}"),
        )
    })?;
    let candidate = candidate_commit(repo, &paths, &message_file);
    let _ = fs::remove_file(&message_file);
    let (tree_id, commit) = candidate?;
    check_message(root, &commit)?;

    // Права профиля и ослабление храповика — относительно HEAD, родителя.
    land_rights::check(repo, id, &commit).map_err(|refusal| {
        // Подписать коммит, которого ещё нет, нельзя: подписанное ослабление
        // приземляется парой commit и work land.
        if refusal.code() == code::LOOSEN_UNSIGNED {
            refused(
                code::LOOSEN_SIGN_DONE,
                format!(
                    "{}; work done cannot satisfy loosen_requires_signature",
                    refusal.reason()
                ),
            )
        } else {
            refusal
        }
    })?;
    let journal = repo.config.journal_dir();
    let hash = proof::content_hash(root, &journal, &commit).ok_or_else(|| {
        usage(
            code::TREE_NOT_READ,
            "the tree of the future commit cannot be read",
        )
    })?;
    resolve_proofs(repo, &work, &commit, &mut args.proofs)?;
    let (verdict, prose) = full_gate_run(repo, &commit).map_err(|problem| {
        refused(
            code::FULL_TIER_FAILED,
            format!("the full gate tier did not pass on the tree of the future commit: {problem}"),
        )
    })?;
    // Доказательство для хэша: хук pre-commit не прогонит содержание снова.
    if let Err(error) = proof::record(&repo.common_dir, &hash, &prose, Some(&verdict.json())) {
        eprintln!("work done: proof not written: {error}");
    }

    let events = landing_events(
        &number,
        stage,
        hash,
        structured(&verdict),
        SELF_COMMIT,
        args.proofs,
    );
    // Срез последней работы: решение о closed принимается под локом по свежей
    // свёртке журнала, с учётом приземления этим коммитом.
    let slice_note = std::cell::RefCell::new(String::new());
    let mut events = events;
    let decide = || {
        // Под локом: файлы за время калитки не менялись, иначе событие
        // ссылалось бы на дерево, которого в коммите нет.
        match candidate_tree(repo, &paths) {
            Some(now) if now == tree_id => {}
            _ => {
                return Err(refused(
                    code::TREE_CHANGED,
                    "the listed files changed between the gate and the commit",
                ))
            }
        }
        if let Some(note) = autoclose(&number, work.slice.as_deref(), &mut events) {
            *slice_note.borrow_mut() = note;
        }
        Ok((events, text))
    };
    let tail = || {
        format!(
            "work {id} is landed by this commit (commit = {SELF_COMMIT})\n{}",
            slice_note.borrow()
        )
    };
    let code = crate::work_journal::record_and_commit_with_paths(repo, decide, &tail, &paths)?;
    if code == 0 {
        crate::claims::release(repo, id);
        crate::outcome::data(
            "landed",
            format!(
                "{{\"work\":{},\"commit\":{}}}",
                crate::format::string(id),
                crate::format::string(SELF_COMMIT)
            ),
        );
    }
    Ok(code)
}

/// Дописывает closed среза, если приземляемая работа последняя и контракт
/// среза исполняется; возвращает строку ответа о срезе (пусто — говорить не о
/// чем).
fn autoclose(
    number: &str,
    slice: Option<&str>,
    events: &mut Vec<dacc_journal::Event>,
) -> Option<String> {
    let context = crate::work::Context::open().ok()?;
    match crate::work_close::on_landing(&context, number, slice) {
        crate::work_close::Autoclose::NotLast => None,
        crate::work_close::Autoclose::Close(event) => {
            let slice = slice.unwrap_or_default();
            events.push(event);
            Some(format!("slice {slice} is closed by this commit\n"))
        }
        crate::work_close::Autoclose::Stays(reason) => {
            let slice = slice.unwrap_or_default();
            Some(format!("slice {slice} stays open: {reason}\n"))
        }
    }
}

/// Пути содержания: названные или набор по умолчанию, и запись работы, если
/// она новая или изменена.
fn content_paths(
    context: &crate::work::Context,
    id: &str,
    explicit: &[OsString],
) -> Result<Vec<OsString>, Refusal> {
    let root = context.repo.root.as_path();
    let mut paths: Vec<OsString> = if explicit.is_empty() {
        default_paths(root)
    } else {
        explicit.to_vec()
    };
    let record = format!("{}/{id}.rs", context.repo.config.work_dir());
    let changed =
        git::read(root, &["status", "--porcelain", "--", &record]).is_some_and(|s| !s.is_empty());
    if changed
        && !paths
            .iter()
            .any(|path| path.to_str() == Some(record.as_str()))
    {
        paths.push(OsString::from(record));
    }
    if paths.is_empty() {
        return Err(usage(
            code::NO_PATHS_LISTED,
            "no paths listed and no modified tracked files to commit by default",
        ));
    }
    if let Some(nested) = nested_repository(root, &paths) {
        return Err(usage(
            code::NESTED_REPOSITORY,
            format!("{nested} is (or lies in) a nested git repository: git would record it as a gitlink"),
        ));
    }
    Ok(paths)
}

/// Сообщение с трейлером основания и добавленными трейлерами. Трейлер другой
/// работы — отказ: коммит приземляет одну работу.
fn with_trailers(text: &str, id: &str, extra: &[String]) -> Result<String, Refusal> {
    let basis = format!("Dacc-Work: {id}");
    if let Some(other) = text
        .lines()
        .find(|line| line.starts_with("Dacc-Work:") && *line != basis)
    {
        return Err(usage(
            code::USAGE,
            format!("the message says `{other}`, but the command lands {id}"),
        ));
    }
    let body = text.trim_end();
    let present: Vec<&str> = body.lines().collect();
    let mut wanted: Vec<&str> = Vec::new();
    if !present.contains(&basis.as_str()) {
        wanted.push(&basis);
    }
    wanted.extend(
        extra
            .iter()
            .map(String::as_str)
            .filter(|trailer| !present.contains(trailer)),
    );
    if wanted.is_empty() {
        return Ok(format!("{body}\n"));
    }
    // Трейлеры продолжают последний абзац, если он сам из трейлеров.
    let continues = body
        .rsplit_once("\n\n")
        .is_some_and(|(_, tail)| tail.lines().all(trailer_like));
    let separator = if continues { "\n" } else { "\n\n" };
    Ok(format!("{body}{separator}{}\n", wanted.join("\n")))
}

/// Строка вида `Ключ: значение` без пробелов в ключе.
fn trailer_like(line: &str) -> bool {
    line.split_once(": ")
        .is_some_and(|(key, _)| !key.is_empty() && !key.contains(' '))
}

/// Дерево будущего коммита: HEAD с путями из рабочего дерева, во временном
/// индексе. `None` — git отказал.
fn candidate_tree(repo: &git::Repo, paths: &[OsString]) -> Option<String> {
    let index = repo.git_dir.join(layout::DONE_INDEX);
    let _ = fs::remove_file(&index);
    let run = |args: &[&str], paths: &[OsString]| {
        git::command(&repo.root)
            .env("GIT_INDEX_FILE", &index)
            .args(args)
            .args(paths)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    };
    let built = run(&["read-tree", "HEAD"], &[]) && run(&["add", "-A", "--"], paths);
    let tree = built
        .then(|| {
            git::command(&repo.root)
                .env("GIT_INDEX_FILE", &index)
                .arg("write-tree")
                .stderr(Stdio::null())
                .output()
                .ok()
                .filter(|out| out.status.success())
                .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        })
        .flatten();
    let _ = fs::remove_file(&index);
    tree
}

/// Висячий коммит дерева будущего коммита поверх HEAD с сообщением из файла.
/// Тот же дерево, что и у HEAD, — отказ: коммитить нечего.
fn candidate_commit(
    repo: &git::Repo,
    paths: &[OsString],
    message: &Path,
) -> Result<(String, String), Refusal> {
    let root = repo.root.as_path();
    let tree = candidate_tree(repo, paths).ok_or_else(|| {
        refused(
            code::GIT_ADD_FAILED,
            "git add failed on the listed paths: the tree of the future commit is not built",
        )
    })?;
    if git::read(root, &["rev-parse", "HEAD^{tree}"]).as_deref() == Some(tree.as_str()) {
        return Err(refused(
            code::NOTHING_TO_COMMIT,
            "nothing to commit in the listed paths",
        ));
    }
    let commit = git::command(root)
        .args(["commit-tree", &tree, "-p", "HEAD", "-F"])
        .arg(message)
        .stderr(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .ok_or_else(|| {
            usage(
                code::TREE_NOT_READ,
                "git commit-tree did not create the commit object of the future tree",
            )
        })?;
    Ok((tree, commit))
}

/// Проверка сообщения по дереву будущего коммита: форма темы, основание,
/// допрос и ослабление храповика — всё, что хук commit-msg проверит по индексу.
fn check_message(root: &Path, commit: &str) -> Result<(), Refusal> {
    let checked = message::check_commit(root, commit)
        .map_err(|problem| usage(code::MESSAGE_CONFIG, problem))?;
    let Some(first) = checked.problems.first() else {
        return Ok(());
    };
    let more = checked.problems.len() - 1;
    let reason = if more > 0 {
        format!("{} (and {more} more)", first.text)
    } else {
        first.text.clone()
    };
    Err(refused(first.code, reason))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trailers_join_the_last_trailer_block_or_start_one() {
        let plain = with_trailers("[FEAT](cli): тема\n\nтело\n", "w-1", &[]).unwrap();
        assert_eq!(plain, "[FEAT](cli): тема\n\nтело\n\nDacc-Work: w-1\n");
        let block =
            with_trailers("[FEAT](cli): тема\n\nDacc-Loosen: причина\n", "w-1", &[]).unwrap();
        assert_eq!(
            block,
            "[FEAT](cli): тема\n\nDacc-Loosen: причина\nDacc-Work: w-1\n"
        );
        let present = with_trailers("[FEAT](cli): тема\n\nDacc-Work: w-1\n", "w-1", &[]).unwrap();
        assert_eq!(present, "[FEAT](cli): тема\n\nDacc-Work: w-1\n");
        let extra = with_trailers(
            "[FEAT](cli): тема\n",
            "w-1",
            &["Dacc-Loosen: ок".to_owned()],
        )
        .unwrap();
        assert_eq!(
            extra,
            "[FEAT](cli): тема\n\nDacc-Work: w-1\nDacc-Loosen: ок\n"
        );
    }

    #[test]
    fn another_work_trailer_is_refused() {
        let error = with_trailers("[FEAT](cli): тема\n\nDacc-Work: w-2\n", "w-1", &[]).unwrap_err();
        assert!(error.reason().contains("w-2"), "{}", error.reason());
    }

    #[test]
    fn arguments_take_message_proofs_and_paths() {
        let args = Args::parse(&["-m", "тема", "--red-before", "t", "--", "a", "b"]).unwrap();
        assert!(matches!(args.message, Message::Inline(ref parts) if parts == &["тема"]));
        assert_eq!(args.proofs.len(), 1);
        assert_eq!(args.paths, [OsString::from("a"), OsString::from("b")]);
        for bad in [
            &["--", "a"][..],
            &["-m", "т", "-F", "f"],
            &["-m", "т", "x"],
            &["-m"],
        ] {
            assert!(Args::parse(bad).is_err(), "{bad:?}");
        }
    }
}
