//! Запуск git: команда с закреплённой настройкой и чтение её вывода.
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
//!
//! Тесты закрепления лежат в `mod tests` модуля `git` (`git.rs`) и вызывают `read` через его
//! реэкспорт. Их не переносят: ключ базы дублей `tools/baseline/dupes.txt` привязан к файлу.
use std::path::Path;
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
