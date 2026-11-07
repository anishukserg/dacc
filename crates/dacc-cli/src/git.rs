//! Запуск git.
//!
//! DACC читает git как данные: историю, деревья, сообщения и состояние файлов разбирает
//! код, и форма вывода обязана быть той, которую он ждёт. Настройка пользователя, которая
//! форму меняет, закреплена в [`command`] ключом `-c` перед подкомандой; остальное
//! остаётся пользовательским (`commit.gpgSign`, хуки, идентичность). Закреплено то, что
//! измерено на git 2.55:
//!
//! - `log.follow=false`: с `true` команда `git log -- <один путь>` ведёт себя как
//!   `--follow` и не выводит слияния, поэтому слияние, внёсшее ключ в `dacc.toml`, пропадало
//!   из истории файла;
//! - `log.showSignature=false`: с `true` вывод `git log --format=…` начинается строками
//!   проверки подписи подписанного коммита, и тема или трейлер коммита читались бы со
//!   строки gpg;
//! - `status.showUntrackedFiles=normal`: с `no` `git status --porcelain -- <путь>` не
//!   называет новый файл, и запись, ещё не добавленная в индекс, не казалась изменённой.
//!
//! Проверенное и не закреплённое: `i18n.logOutputEncoding` и `log.showRoot` вывод вызовов
//! инструмента не меняют (измерено); `core.quotePath` меняет только не-ASCII имена в
//! выводе без `-z`, а инструмент читает там имена реестра — ASCII. Цвет отключён флагом
//! `--no-color` там, где читается diff.

use crate::code::{self, Code};
use crate::config::Config;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Ключи настройки, закреплённые за каждой командой git (см. документацию модуля).
const PINNED: [&str; 6] = [
    "-c",
    "log.follow=false",
    "-c",
    "log.showSignature=false",
    "-c",
    "status.showUntrackedFiles=normal",
];

/// Команда git в каталоге `dir`: настройка, меняющая форму читаемого вывода, закреплена.
pub fn command(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(dir).args(PINNED);
    cmd
}

/// Стандартный вывод git без завершающих переводов строки; `None`, если git не
/// запустился или завершился с ошибкой.
pub fn read(dir: &Path, args: &[&str]) -> Option<String> {
    let out = command(dir)
        .args(args)
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim_end().to_owned())
}

/// Завершилась ли команда git успехом; вывод отбрасывается.
pub fn succeeds(dir: &Path, args: &[&str]) -> bool {
    command(dir)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// Репозиторий: корень рабочего дерева, каталог git этой рабочей копии, общий
/// каталог git репозитория и настройка рабочего дерева (решение 20).
///
/// В связанной рабочей копии каталоги разные, и разделение содержательно.
/// Приватное принадлежит копии: индекс, блокировка коммита, выгрузка дерева.
/// Общее принадлежит репозиторию: доказательства калитки и список имён внешних
/// проектов. Иначе калитка, пройденная в изолированной сессии, переставала бы
/// быть доказательством для того же дерева (решения 4, 9 и 15).
pub struct Repo {
    pub root: PathBuf,
    pub git_dir: PathBuf,
    pub common_dir: PathBuf,
    pub config: Config,
}

/// Отказ открытия репозитория: код причины и её текст. Негодная настройка
/// имеет свой код (`config-key`): исправление ведёт к `dacc.toml`, а не
/// «внутрь репозитория».
#[derive(Debug)]
pub struct DiscoverError {
    pub code: Code,
    pub reason: String,
}

impl std::fmt::Display for DiscoverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.reason)
    }
}

impl Repo {
    /// Репозиторий, которому принадлежит каталог `dir`, с настройкой из его
    /// рабочего дерева. `Err` — не репозиторий или негодная настройка: по
    /// испорченной настройке инструмент не работает.
    ///
    /// Общий каталог берётся в абсолютной форме; у git без такой формы он
    /// читается относительным и раскрывается от `dir`.
    pub fn discover(dir: &Path) -> Result<Repo, DiscoverError> {
        let not_repo = || DiscoverError {
            code: code::REPO_DISCOVER,
            reason: "not a git repository".to_owned(),
        };
        let root = read(dir, &["rev-parse", "--show-toplevel"]).ok_or_else(not_repo)?;
        let git_dir = read(dir, &["rev-parse", "--absolute-git-dir"]).ok_or_else(not_repo)?;
        let common_dir = read(
            dir,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        )
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| {
            read(dir, &["rev-parse", "--git-common-dir"])
                .map(|path| dir.join(path))
                .and_then(|path| fs::canonicalize(path).ok())
        })
        .unwrap_or_else(|| PathBuf::from(&git_dir));
        let root = PathBuf::from(root);
        let config = Config::read_dir(&root).map_err(|reason| DiscoverError {
            code: code::CONFIG_KEY,
            reason,
        })?;
        Ok(Repo {
            root,
            git_dir: PathBuf::from(git_dir),
            common_dir,
            config,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Каталог под репозиторий теста.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("dacc-git-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("каталог");
        plain(&dir, &["init", "-q"]);
        for (key, value) in [("user.name", "t"), ("user.email", "t@t")] {
            plain(&dir, &["config", key, value]);
        }
        dir
    }

    /// git теста без инструмента: настройка репозитория задаётся прямо.
    fn plain(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git")
            .current_dir(dir)
            .args(args)
            .output()
            .expect("git");
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    /// `log.follow = true` превращает `git log -- <путь>` в `--follow`, и слияния
    /// пропадают: инструмент читает историю файла как данные, и настройка пользователя
    /// эту форму не меняет.
    #[test]
    fn log_follow_does_not_hide_the_merges_of_a_file() {
        let dir = scratch("follow");
        let write = |text: &str| fs::write(dir.join("f.txt"), text).expect("файл");
        write("a\n");
        plain(&dir, &["add", "-A"]);
        plain(&dir, &["commit", "-q", "-m", "base"]);
        plain(&dir, &["checkout", "-q", "-b", "side"]);
        write("a\n# side\n");
        plain(&dir, &["commit", "-qam", "side"]);
        plain(&dir, &["checkout", "-q", "-"]);
        write("a\n# main\n");
        plain(&dir, &["commit", "-qam", "main"]);
        let merged = Command::new("git")
            .current_dir(&dir)
            .args(["merge", "-q", "--no-commit", "side"])
            .output()
            .expect("git");
        assert!(!merged.status.success(), "слияние без конфликта");
        write("a\nresolved\n");
        plain(&dir, &["add", "-A"]);
        plain(&dir, &["commit", "-qm", "merge"]);
        plain(&dir, &["config", "log.follow", "true"]);
        let listed = read(
            &dir,
            &["log", "--format=%H", "--full-history", "--", "f.txt"],
        );
        assert_eq!(listed.expect("log").lines().count(), 4);
        let _ = fs::remove_dir_all(&dir);
    }

    /// `log.showSignature = true` добавляет в вывод `--format` строки проверки подписи.
    #[test]
    fn show_signature_adds_no_lines_to_a_formatted_log() {
        let dir = scratch("signature");
        plain(&dir, &["commit", "-q", "--allow-empty", "-m", "first"]);
        let raw = plain(&dir, &["cat-file", "commit", "HEAD"]);
        let (header, message) = raw.split_once("\n\n").expect("сообщение");
        let signed = format!("{header}\ngpgsig -----BEGIN PGP SIGNATURE-----\n \n fake\n -----END PGP SIGNATURE-----\n\n{message}\n");
        fs::write(dir.join("signed.txt"), signed).expect("файл");
        let sha = plain(&dir, &["hash-object", "-t", "commit", "-w", "signed.txt"]);
        plain(&dir, &["reset", "-q", "--hard", &sha]);
        let stub = dir.join("stub-gpg");
        fs::write(&stub, "#!/bin/sh\necho 'gpg: stub-report' >&2\nexit 1\n").expect("заглушка");
        fs::set_permissions(&stub, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .expect("права");
        plain(
            &dir,
            &["config", "gpg.program", stub.to_str().expect("путь")],
        );
        plain(&dir, &["config", "log.showSignature", "true"]);
        assert!(
            plain(&dir, &["log", "-1", "--format=%H"]).starts_with("gpg:"),
            "контроль"
        );
        let line = read(&dir, &["log", "-1", "--format=%H"]).expect("log");
        assert_eq!(line, sha, "{line}");
        let _ = fs::remove_dir_all(&dir);
    }

    /// `status.showUntrackedFiles = no` прячет новый файл из `status --porcelain`:
    /// инструмент спрашивает о грязном пути, и ответ не зависит от настройки.
    #[test]
    fn untracked_files_are_listed_whatever_the_status_setting() {
        let dir = scratch("status");
        plain(&dir, &["commit", "-q", "--allow-empty", "-m", "first"]);
        plain(&dir, &["config", "status.showUntrackedFiles", "no"]);
        fs::write(dir.join("new.txt"), "x\n").expect("файл");
        assert_eq!(plain(&dir, &["status", "--porcelain", "--", "new.txt"]), "");
        let status = read(&dir, &["status", "--porcelain", "--", "new.txt"]);
        assert_eq!(status.as_deref(), Some("?? new.txt"));
        let _ = fs::remove_dir_all(&dir);
    }
}
