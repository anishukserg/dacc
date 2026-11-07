//! Начальное утверждение прав (работа w-admission-bootstrap, defect-fix к
//! w-admission-loosen). Права в силе читаются из дерева до коммита и требуют,
//! чтобы каждая выдача была приземлена держателем права. Проект, перешедший с
//! версии до правила, этого не может: в 0.6.0 выдачи не приземлены по своему
//! хэшу, а права `loosen` нет ни у кого (его не было), и выдать его — тоже
//! выдача; в 0.5.2 записей допуска в родителе нет совсем. Тупик закрывает одно
//! начальное приземление.
//!
//! Условие: ни в одном коммите истории родителя не было ключа
//! `admission_approved_through` в `dacc.toml`, и приземляемый коммит этот ключ
//! вводит. Тогда права читаются из дерева самого коммита, а проверка
//! неприземлённых выдач пропускается: выдача `loosen` в этом коммите считается
//! приземлённой этим приземлением. Событие журнала несёт `bootstrap = "true"`,
//! и калитка принимает пометку только при том же условии.
//!
//! Повтор невозможен: история помнит ключ, даже если его потом сняли, а
//! `loosen` сузили. Проверка идёт по истории (`git log -S`), а не по дереву
//! родителя. Профиль всё равно объявляется, а не удостоверяется (модель угроз —
//! в `admission::rights_in_force`): начальное приземление открыто тому, кто
//! первым назвался держателем права в своём дереве, но один раз, с названным
//! ослаблением и с отсечкой, которая не даёт прошлым выдачам остаться
//! неодобренными.

use super::admission::{tree_records, Records};
use crate::code;
use crate::config::Config;
use crate::git::{self, Repo};
use crate::layout;
use crate::loosening::{resolve_cutoff, CUTOFF_KEY};
use crate::work::{refused, short, usage, Refusal};
use std::path::Path;

/// Начальное приземление ещё возможно: ключа границы нет ни в дереве `parent`,
/// ни в одном коммите его истории. `Err` — историю не прочитать: гарантия не
/// молчит там, где не может проверить.
pub(crate) fn open(root: &Path, parent: &str) -> Result<bool, String> {
    let spec = format!("{parent}:{}", layout::CONFIG);
    if git::read(root, &["show", &spec]).is_some_and(|text| text.contains(CUTOFF_KEY)) {
        return Ok(false);
    }
    // `--full-history -m`: ключ, внесённый на любой ветви слияния или самим
    // слиянием, виден, а не скрыт упрощением истории.
    let log = git::read(
        root,
        &[
            "log",
            "--no-textconv",
            "--full-history",
            "-m",
            "--format=%H",
            "-S",
            CUTOFF_KEY,
            parent,
            "--",
            layout::CONFIG,
        ],
    )
    .ok_or_else(|| format!("the history of {parent} cannot be read"))?;
    Ok(log.is_empty())
}

/// Права начального приземления коммита `commit` с родителем `parent`:
/// записи допуска из дерева самого коммита. `None` — начальное приземление не
/// применимо (ключ уже был в истории или коммит его не вводит). Ключ, который
/// не называет коммит истории родителя, — отказ: проект остался бы с
/// нерешаемой границей и без возможности приземлять.
pub(crate) fn records(repo: &Repo, commit: &str, parent: &str) -> Result<Option<Records>, Refusal> {
    let root = repo.root.as_path();
    let unread = |error: String| {
        usage(
            code::TREE_NOT_READ,
            format!("the bootstrap condition cannot be checked: {error}"),
        )
    };
    let config = Config::read_tree(root, commit).map_err(unread)?;
    let Some(value) = config.admission_approved_through else {
        return Ok(None);
    };
    if !open(root, parent).map_err(unread)? {
        return Ok(None);
    }
    let in_history = resolve_cutoff(root, &value)
        .is_some_and(|hash| git::succeeds(root, &["merge-base", "--is-ancestor", &hash, parent]));
    if !in_history {
        return Err(refused(
            code::APPROVED_THROUGH_UNRESOLVED,
            format!(
                "admission_approved_through = {value} in dacc.toml of commit {} names no commit in the history of its parent: a bootstrap landing sets the boundary at an existing commit",
                short(commit)
            ),
        ));
    }
    Ok(Some(tree_records(repo, commit)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) {
        let status = Command::new("git").current_dir(dir).args(args).status();
        assert!(status.expect("git").success(), "{args:?}");
    }

    /// Драйвер textconv на `*.toml` сводит файл к одной строке, и `git log -S` не находит
    /// ключ, который был в истории: начальное приземление открылось бы второй раз.
    /// Ключ был и снят: дерево родителя его не содержит, судит история.
    #[test]
    fn the_bootstrap_stays_closed_under_a_textconv_driver() {
        let dir = std::env::temp_dir().join(format!("dacc-bootstrap-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("каталог");
        git(&dir, &["init", "-q"]);
        for (key, value) in [("user.name", "t"), ("user.email", "t@t")] {
            git(&dir, &["config", key, value]);
        }
        let write = |text: &str| std::fs::write(dir.join("dacc.toml"), text).expect("файл");
        write(&format!("{CUTOFF_KEY} = \"abc1234\"\n"));
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-q", "-m", "ключ"]);
        write("doctest_floor = \"0\"\n");
        git(&dir, &["commit", "-qam", "ключ снят"]);
        let script = dir.join("textconv.sh");
        std::fs::write(&script, "#!/bin/sh\necho converted\n").expect("драйвер");
        let mode = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(&script, mode).expect("права");
        std::fs::write(dir.join(".git/info/attributes"), "*.toml diff=tx\n").expect("атрибуты");
        git(
            &dir,
            &["config", "diff.tx.textconv", script.to_str().expect("путь")],
        );
        assert_eq!(open(&dir, "HEAD"), Ok(false));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
