//! Захват работы между рабочими копиями (работа w-journal-claims, ADR-57).
//!
//! Журнал и блокировка записи у каждой связанной копии свои, и без общего
//! знания две копии выдают себе одну работу. Захват — ссылка
//! `refs/dacc/claims/<работа>` в общем каталоге git, указывающая на blob
//! `worktree=<корень копии>`. Создаётся она `git update-ref` с пустым
//! ожидаемым значением, поэтому из двух одновременных захватов выигрывает один.
//! Захват копии, которой больше нет в `git worktree list`, свободен: его
//! перехватывает `update-ref` с ожиданием прежнего значения.

use crate::code;
use crate::git::{self, Repo};
use crate::work::{record_and_commit, refused, usage, Context, Record, Refusal};
use dacc_journal::Event;
use std::io::Write;
use std::path::Path;
use std::process::Stdio;

/// Число попыток захвата при гонке за освободившуюся ссылку.
const ATTEMPTS: usize = 3;

/// Захват, прочитанный из общего хранилища ссылок.
pub(crate) struct Claim {
    pub work: String,
    /// Объект-значение ссылки: ожидаемое значение для снятия и перехвата.
    pub oid: String,
    /// Корень копии-владельца.
    pub worktree: String,
}

fn ref_name(work: &str) -> String {
    format!("refs/dacc/claims/{work}")
}

/// Все захваты репозитория; ссылка с нечитаемым значением пропускается.
pub(crate) fn all(repo: &Repo) -> Vec<Claim> {
    let listing = git::read(
        &repo.root,
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            "refs/dacc/claims/",
        ],
    )
    .unwrap_or_default();
    listing
        .lines()
        .filter_map(|line| {
            let (name, oid) = line.split_once(' ')?;
            let work = name.strip_prefix("refs/dacc/claims/")?;
            let text = git::read(&repo.root, &["cat-file", "blob", oid])?;
            let worktree = text.strip_prefix("worktree=")?.trim_end();
            Some(Claim {
                work: work.to_owned(),
                oid: oid.to_owned(),
                worktree: worktree.to_owned(),
            })
        })
        .collect()
}

/// Корни живых рабочих копий: учтённых `git worktree list` и не помеченных
/// как устаревшие; каталог, исчезнувший с диска, копией не считается.
fn live_worktrees(repo: &Repo) -> Vec<String> {
    let listing = git::read(&repo.root, &["worktree", "list", "--porcelain"]).unwrap_or_default();
    let mut live = Vec::new();
    for block in listing.split("\n\n") {
        let path = block
            .lines()
            .find_map(|line| line.strip_prefix("worktree "));
        let prunable = block.lines().any(|line| line.starts_with("prunable"));
        if let Some(path) = path.filter(|path| !prunable && Path::new(path).exists()) {
            live.push(path.to_owned());
        }
    }
    live
}

fn mine(repo: &Repo) -> String {
    repo.root.to_string_lossy().into_owned()
}

/// Захваты, которые держат другие живые копии.
pub(crate) fn foreign(repo: &Repo) -> Vec<Claim> {
    let me = mine(repo);
    let live = live_worktrees(repo);
    all(repo)
        .into_iter()
        .filter(|claim| claim.worktree != me && live.contains(&claim.worktree))
        .collect()
}

fn refuse(claim: &Claim) -> Refusal {
    refused(
        code::WORK_CLAIMED,
        format!(
            "work {} is claimed by the worktree {}",
            claim.work, claim.worktree
        ),
    )
}

/// Отказ, если работу держит другая живая копия.
pub(crate) fn refuse_foreign(repo: &Repo, work: &str) -> Result<(), Refusal> {
    match foreign(repo).into_iter().find(|claim| claim.work == work) {
        Some(claim) => Err(refuse(&claim)),
        None => Ok(()),
    }
}

/// Записывает blob с владельцем захвата и возвращает его объект.
fn write_holder(repo: &Repo) -> Result<String, Refusal> {
    let failed = |problem: String| {
        usage(
            code::CLAIM_NOT_WRITTEN,
            format!("the claim cannot be written: {problem}"),
        )
    };
    let mut child = git::command(&repo.root)
        .args(["hash-object", "-w", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| failed(error.to_string()))?;
    let text = format!("worktree={}\n", mine(repo));
    child
        .stdin
        .take()
        .ok_or_else(|| failed("no stdin".to_owned()))?
        .write_all(text.as_bytes())
        .map_err(|error| failed(error.to_string()))?;
    let out = child
        .wait_with_output()
        .map_err(|error| failed(error.to_string()))?;
    let oid = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    if out.status.success() && !oid.is_empty() {
        Ok(oid)
    } else {
        Err(failed("git hash-object failed".to_owned()))
    }
}

/// Захватывает работу для этой копии. Свободная работа создаётся атомарно;
/// захват устаревшей копии перехватывается с ожиданием его значения; свой
/// захват остаётся как есть. Возвращает объект захвата.
pub(crate) fn acquire(repo: &Repo, work: &str) -> Result<String, Refusal> {
    let name = ref_name(work);
    let new = write_holder(repo)?;
    for _ in 0..ATTEMPTS {
        if git::succeeds(&repo.root, &["update-ref", &name, &new, ""]) {
            return Ok(new);
        }
        let Some(claim) = all(repo).into_iter().find(|claim| claim.work == work) else {
            continue;
        };
        if claim.worktree == mine(repo) {
            return Ok(claim.oid);
        }
        if live_worktrees(repo).contains(&claim.worktree) {
            return Err(refuse(&claim));
        }
        if git::succeeds(&repo.root, &["update-ref", &name, &new, &claim.oid]) {
            return Ok(new);
        }
    }
    Err(refused(
        code::CLAIM_CONTENDED,
        format!("work {work} is contended: its claim keeps changing"),
    ))
}

/// Снимает захват с ожиданием его значения: чужой или перехваченный захват не
/// затрагивается.
pub(crate) fn release_object(repo: &Repo, work: &str, oid: &str) {
    let _ = git::succeeds(&repo.root, &["update-ref", "-d", &ref_name(work), oid]);
}

/// Снимает собственный захват работы, если он есть.
pub(crate) fn release(repo: &Repo, work: &str) {
    let me = mine(repo);
    if let Some(claim) = all(repo)
        .into_iter()
        .find(|claim| claim.work == work && claim.worktree == me)
    {
        release_object(repo, work, &claim.oid);
    }
}

/// Запись события работы с освобождением захвата: захват снимается, когда
/// коммит события удался.
pub(crate) fn record(
    repo: &Repo,
    work: &str,
    events: Vec<Event>,
    message: &str,
) -> Result<u8, Refusal> {
    let code = record_and_commit(repo, events, message)?;
    if code == 0 {
        release(repo, work);
    }
    Ok(code)
}

impl Context {
    /// Запись работы из плана для команды, решающей её судьбу (land, drop):
    /// работа, захваченная другой копией, не приземляется и не бросается.
    pub(crate) fn own_work(&self, id: &str) -> Result<Record, Refusal> {
        refuse_foreign(&self.repo, id)?;
        self.work(id)
    }
}
