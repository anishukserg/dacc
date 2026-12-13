//! Запуск git.
//!
//! DACC читает git как данные: историю, деревья, сообщения, патчи и состояние файлов
//! разбирает код, и форма вывода обязана быть той, которую он ждёт. Настройка пользователя,
//! которая форму меняет, закреплена в [`command`] ключом `-c` перед подкомандой; остальное
//! остаётся пользовательским (`commit.gpgSign`, идентичность). Закреплено то, что измерено
//! на git 2.55, и каждое закреплённое значение — умолчание самого git (`git help config`):
//!
//! - `log.follow=false` (умолчание: не задан, то есть выключен): с `true` команда
//!   `git log -- <один путь>` ведёт себя как `--follow` и не выводит слияния, поэтому
//!   слияние, внёсшее ключ в `dacc.toml`, пропадало из истории файла;
//! - `log.showSignature=false` (умолчание: выключен): с `true` вывод `git log --format=…`
//!   начинается строками проверки подписи подписанного коммита, и тема или трейлер
//!   коммита читались бы со строки gpg;
//! - `log.showRoot=true` (умолчание: «True by default»): с `false` `git log -p` и
//!   `git show` не печатают патч корневого коммита, и приземление `self` в нём «не в
//!   истории»;
//! - `status.showUntrackedFiles=normal` (умолчание: «defaults to normal»): с `no`
//!   `git status --porcelain -- <путь>` не называет новый файл, и запись, ещё не
//!   добавленная в индекс, не казалась изменённой.
//!
//! Закрепление видят и хуки, которые запускают команды этого модуля (`git commit`):
//! git передаёт `-c` потомкам через `GIT_CONFIG_PARAMETERS`. Раз закреплены умолчания git,
//! хук видит умолчания по этим четырём ключам и ничего больше: остальная настройка
//! пользователя (хуки, `commit.gpgSign`, идентичность) доходит до него как есть.
//!
//! Драйвер textconv (`diff.<имя>.textconv` и атрибут `diff=<имя>`) ключом не закрепить: он
//! приходит из `.gitattributes` и `.git/info/attributes`. Каждая команда, которая читает
//! содержимое патча, получает `--no-textconv`: `git log -p` журнала
//! (`gate/journal_self.rs`: им же находят приземление `self` выдачи прав, `loosening/grants.rs`),
//! `git log -S` по ключу границы (`access/bootstrap.rs`) и `git diff --cached --quiet`
//! перед коммитом (`commit/stage.rs`). `--no-ext-diff` textconv не отменяет.
//!
//! Опорное дерево слияния (`loosening::reference`) читает `git merge-tree --write-tree`, и результат
//! зависит от настройки слияния: ключи, которые его меняют, закреплены `-c` в самой команде
//! (`reference::automatic::merge_tree`) умолчаниями git: `merge.renames=true` (без значения умолчание
//! берёт `diff.renames`, то есть true; с `false` переименованный файл с правкой на другой стороне —
//! конфликт), `merge.directoryRenames=conflict` и `merge.renormalize=false`. Разность путей читается с
//! `--no-renames`, патчей слияние не читает, и `--no-textconv` ему не нужен. `git commit-tree` для
//! шага октопуса получает имя и дату в окружении: подпись у него только по флагу.
//!
//! Атрибуты и драйверы слияния результат тоже меняют: атрибут `merge` (`union`, `ours`, драйвер из
//! `merge.<имя>.driver`) приходит из выгрузки, `.git/info/attributes`, `core.attributesFile` и
//! системного файла, драйвер по умолчанию — из `merge.default`. Источником назван не `.gitattributes`
//! коммита слияния, а то, что читает git при вызове, поэтому опорное дерево и пересмотр старого
//! слияния зависели бы от выгрузки HEAD. Команды опорного дерева (`reference::automatic::attribute_free`)
//! читают атрибуты из пустого дерева (`GIT_ATTR_SOURCE`; git с 2.41, прежний git переменную не знает и
//! читает выгрузку), `core.attributesFile` указывает на нулевое устройство (`platform::NULL_DEVICE`), а
//! `merge.default` — пустое имя: встроенное трёхстороннее слияние. Значение `text` не годится, потому что
//! драйвер `merge.text.driver` из настройки ищется прежде встроенного (измерено на git 2.55). По той
//! же причине пустое имя выберет драйвер с пустым именем, если он есть в настройке (`merge..driver`,
//! подсекция `[merge ""]`, ключ из окружения): его находит `git config --get merge..driver`, и слияние
//! судится против каждого родителя; прочие настроенные драйверы, на которые не указывает ни один
//! атрибут, не вызываются. `.git/info/attributes` и системный файл флагом не отключить: `git
//! check-attr merge` с тем же закреплением называет пути ручек, у которых атрибут задан, и такой путь
//! судится против каждого родителя, как файл в конфликте. Вердикт о слиянии не зависит от выгрузки
//! HEAD на git с 2.41; на более старом git, который `GIT_ATTR_SOURCE` не знает, зависит, но только в
//! закрытую сторону (атрибут выгрузки назван `git check-attr`).
//!
//! Проверено и не закреплено: `i18n.logOutputEncoding` вывод вызовов инструмента не меняет;
//! `core.quotePath` меняет только не-ASCII имена в выводе без `-z`, а инструмент читает там
//! имена реестра — ASCII. Цвет отключён флагом `--no-color` там, где читается diff.

use crate::code::{self, Code};
use crate::config::Config;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Ключи настройки, закреплённые за каждой командой git (см. документацию модуля).
const PINNED: [&str; 8] = [
    "-c",
    "log.follow=false",
    "-c",
    "log.showSignature=false",
    "-c",
    "log.showRoot=true",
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

/// Родители коммита `commit`; у корневого коммита их нет.
pub(crate) fn parents(dir: &Path, commit: &str) -> Vec<String> {
    read(dir, &["rev-list", "--parents", "-n", "1", commit])
        .map(|line| line.split_whitespace().skip(1).map(str::to_owned).collect())
        .unwrap_or_default()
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

/// Как [`succeeds`], но команда работает с индексом `index`, а не с индексом
/// репозитория (`GIT_INDEX_FILE`).
pub(crate) fn succeeds_with_index(dir: &Path, index: &Path, args: &[&str]) -> bool {
    command(dir)
        .env("GIT_INDEX_FILE", index)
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

    /// `log.showRoot = false` прячет патч корневого коммита из `git log -p` и `git show`.
    #[test]
    fn the_patch_of_the_root_commit_is_shown_whatever_log_show_root_says() {
        let dir = scratch("root");
        fs::write(dir.join("f.txt"), "a\n").expect("файл");
        plain(&dir, &["add", "-A"]);
        plain(&dir, &["commit", "-q", "-m", "root"]);
        plain(&dir, &["config", "log.showRoot", "false"]);
        assert!(
            !plain(&dir, &["log", "-p", "--format="]).contains("+a"),
            "контроль"
        );
        let patch = read(&dir, &["log", "-p", "--format="]).expect("log");
        assert!(patch.contains("+a"), "{patch}");
        let shown = read(&dir, &["show", "--format=", "HEAD"]).expect("show");
        assert!(shown.contains("+a"), "{shown}");
        let _ = fs::remove_dir_all(&dir);
    }
}
