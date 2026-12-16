//! Скрипты шага тестов на назначенной машине (решение 85, работа w-remote-tests): тексты для `sh`,
//! экранирование слов и отметки отказов. Логика обмена — в `remote`.
//!
//! Команда на машине — одна ssh-сессия: обёртка ([`WRAPPER`]) держит прогон, внутри него [`outer`] берёт
//! замок каталога машины (`flock -o`: замок держит сам `flock`, дети его не наследуют), а [`inner`]
//! сверяет версии и перечень дерева и заменяется на `cargo nextest run`. Отказ внутри сессии — строка-
//! отметка с одноразовой меткой прогона (`dacc-remote:<метка>:<вид>`) и свой код выхода; отказом считается
//! код вместе со строкой, равной отметке, где бы она ни стояла: метку знает только эта калитка, вывод
//! cargo и тестов её не напечатает.

use super::runner::{NEXTEST_ENV, TREE_ENV};

/// Замок каталога машины занят дольше срока ожидания (код `flock -E`).
pub(super) const BUSY: (&str, i32) = ("busy", 99);
/// Перечень дерева на машине не равен перечню проверяемого дерева.
pub(super) const TREE: (&str, i32) = ("tree", 97);
/// Версии инструментов на машине не равны локальным; после отметки — версии машины.
pub(super) const VERSIONS_DIFFER: (&str, i32) = ("versions", 96);
/// Файл окружения `dacc.testEnv` не читается или не подключается на машине.
pub(super) const ENV_FILE: (&str, i32) = ("env", 95);
/// Сбой до `cargo`: файл замка, каталог дерева, нет `cargo` в окружении машины.
pub(super) const SETUP: (&str, i32) = ("setup", 94);
/// В пробе не хватает программы; первая строка вывода называет её.
pub(super) const MISSING: i32 = 90;

/// Версии инструментов шага тестов: одна команда `sh` у локальной стороны и у машины, чтобы строки
/// сверялись как есть. Выход программы — часть строки: отсутствующий инструмент даёт свою ошибку.
pub(super) const VERSIONS: &str =
    "rustc --version 2>&1; cargo --version 2>&1; cargo nextest --version 2>&1";

/// Перечень дерева в текущем каталоге: путь, содержимое (sha256), цель символьной ссылки и бит
/// исполнения каждого файла в порядке `LC_ALL=C`, одним хешем. Одна команда `sh` у локальной стороны
/// и у машины. Каталоги не входят: git их не хранит, пустого каталога в выгрузке нет.
pub(super) const LISTING: &str = "export LC_ALL=C
{
find . -type f -print0 | sort -z | xargs -0 -r sha256sum
find . -type l -print0 | sort -z | xargs -0 -r -n1 sh -c 'printf \"L %s %s\\n\" \"$1\" \"$(readlink -- \"$1\")\"' sh
find . -type f -perm /111 -print0 | sort -z | xargs -0 -r -n1 printf 'X %s\\n'
} | sha256sum | cut -d' ' -f1";

/// Обёртка прогона: `"$@"` идёт в своём сеансе (`setsid`) со стандартным вводом из `/dev/null`, а
/// сторож держит копию стандартного ввода обёртки и при её конце (калитка умерла, связь оборвалась,
/// sshd закрыл сессию) снимает все процессы сеанса: `TERM`, через 10 секунд `KILL` (`pkill -s`).
/// Группой не обойтись: nextest держит тесты в своих группах. Без неё прогон на машине пережил бы
/// разрыв: у ssh без tty сигнала `SIGHUP` нет. Конец прогона снимает сторожа и добивает остатки сеанса
/// (`KILL`); код выхода обёртки — код прогона. Процесс, ушедший в свой сеанс, не снимается.
pub(super) const WRAPPER: &str = "exec 3<&0
setsid \"$@\" </dev/null 3<&- &
job=$!
setsid sh -c 'cat <&3 >/dev/null; pkill -TERM -s \"$1\"; sleep 10; pkill -KILL -s \"$1\"' sh \"$job\" 3<&3 >/dev/null 2>&1 &
guard=$!
wait \"$job\"
code=$?
kill -TERM -- \"-$guard\" \"$guard\" 2>/dev/null
pkill -KILL -s \"$job\" 2>/dev/null
exit \"$code\"";

/// Слово для `sh` одним словом: в одинарных кавычках, кавычка внутри — `'\''`.
pub(super) fn quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// Отметка отказа `kind` в журнале прогона с меткой `token`.
pub(super) fn mark(token: &str, kind: &str) -> String {
    format!("dacc-remote:{token}:{kind}")
}

/// Проба машины: каталоги есть, нужные программы на месте. Первая нехватка — выход [`MISSING`] и имя
/// программы строкой.
pub(super) fn probe(directories: &[&str]) -> String {
    let dirs: Vec<String> = directories.iter().map(|dir| quote(dir)).collect();
    format!(
        "mkdir -p {} || exit 1; for tool in flock setsid pkill sha256sum find sort xargs cut rsync; do command -v \"$tool\" >/dev/null 2>&1 || {{ echo \"missing $tool\"; exit {MISSING}; }}; done",
        dirs.join(" ")
    )
}

/// Выражение `grep -E` над строками `-u ИМЯ`: имена, которые снимаются перед прогоном, — те же
/// списки, что у локальной очистки (`without_nextest_env`, `tree_command`). Имена снимает `env -u`,
/// а не `unset`: nextest выставляет переменные с дефисом (`NEXTEST_BIN_EXE_cargo-dacc`), их `unset`
/// не принимает.
fn cleared_pattern() -> String {
    let prefixes = NEXTEST_ENV.iter().chain(TREE_ENV.iter()).copied();
    let names = prefixes
        .map(str::to_owned)
        .chain([format!("{}$", crate::hooks::tier::COMMIT_TIER_ENV)])
        .collect::<Vec<_>>();
    format!("^-u ({})", names.join("|"))
}

/// Скрипт под замком. Слова: `$1` метка прогона, `$2` файл окружения (пусто — нет), `$3` дерево, `$4`
/// каталог сборки, `$5` ожидаемый хеш перечня, `$6` ожидаемые версии; остальное — аргументы `cargo`.
/// Порядок: окружение машины, очистка, версии и перечень в каталоге дерева, `exec cargo`. Окружение
/// сборки (каталог, запрет загрузки тулчейна, `CARGO_TERM_COLOR=never`) задано после файла машины,
/// и файл машины его не перекрывает.
fn inner() -> String {
    format!(
        "token=$1; env_file=$2; tree=$3; target=$4; want_list=$5; want_versions=$6
shift 6
mark() {{ printf '%s\\n' \"dacc-remote:$token:$1\"; }}
if [ -n \"$env_file\" ]; then
    {{ [ -r \"$env_file\" ] && ( . \"$env_file\" ) >/dev/null 2>&1; }} || {{ mark {env}; exit {env_code}; }}
    . \"$env_file\"
fi
opts=$(env | sed -n 's/^\\([^= ]*\\)=.*/-u \\1/p' | grep -E {cleared})
clean() {{ env $opts \"$@\"; }}
RUSTUP_AUTO_INSTALL=0; CARGO_TARGET_DIR=$target; CARGO_TERM_COLOR=never; export RUSTUP_AUTO_INSTALL CARGO_TARGET_DIR CARGO_TERM_COLOR
cd \"$tree\" 2>/dev/null || {{ mark {setup}; exit {setup_code}; }}
have=$(clean sh -c {versions_script})
if [ \"$have\" != \"$want_versions\" ]; then mark {versions}; printf '%s\\n' \"$have\"; exit {versions_code}; fi
have=$(clean sh -c {listing_script})
if [ \"$have\" != \"$want_list\" ]; then mark {tree_mark}; exit {tree_code}; fi
command -v cargo >/dev/null 2>&1 || {{ mark {setup}; exit {setup_code}; }}
exec env $opts cargo \"$@\"",
        env = ENV_FILE.0,
        env_code = ENV_FILE.1,
        cleared = quote(&cleared_pattern()),
        setup = SETUP.0,
        setup_code = SETUP.1,
        versions_script = quote(VERSIONS),
        listing_script = quote(LISTING),
        versions = VERSIONS_DIFFER.0,
        versions_code = VERSIONS_DIFFER.1,
        tree_mark = TREE.0,
        tree_code = TREE.1,
    )
}

/// Скрипт сеанса: файл замка, замок `flock -o` на срок ожидания, [`inner`] под ним. Слова: `$1` метка,
/// `$2`..`$6` как у [`inner`], `$7` файл замка, `$8` ожидание замка в секундах; остальное — аргументы
/// `cargo`. Занятый замок — отметка и код [`BUSY`] (код выхода `flock -E`).
fn outer() -> String {
    format!(
        "token=$1; env_file=$2; tree=$3; target=$4; want_list=$5; want_versions=$6; lock=$7; wait=$8
shift 8
mark() {{ printf '%s\\n' \"dacc-remote:$token:$1\"; }}
: >> \"$lock\" 2>/dev/null || {{ mark {setup}; exit {setup_code}; }}
flock -o -w \"$wait\" -E {busy_code} \"$lock\" sh -c {inner} sh \"$token\" \"$env_file\" \"$tree\" \"$target\" \"$want_list\" \"$want_versions\" \"$@\"
code=$?
if [ \"$code\" = {busy_code} ]; then mark {busy}; fi
exit \"$code\"",
        setup = SETUP.0,
        setup_code = SETUP.1,
        busy = BUSY.0,
        busy_code = BUSY.1,
        inner = quote(&inner()),
    )
}

/// Слова сессии, как их примет ssh одной строкой: обёртка, внутри неё [`outer`] и его слова.
pub(super) fn session(words: &[&str], cargo_args: &[String]) -> String {
    let mut line = format!("sh -c {} sh sh -c {} sh", quote(WRAPPER), quote(&outer()));
    for word in words
        .iter()
        .copied()
        .chain(cargo_args.iter().map(String::as_str))
    {
        line.push(' ');
        line.push_str(&quote(word));
    }
    line
}

/// Первая строка журнала без перевода строки.
pub(super) fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or_default()
}

/// Журнал несёт отметку `kind` прогона с меткой `token`: строка, равная отметке, где бы она ни стояла.
pub(super) fn marked(log: &str, token: &str, kind: &str) -> bool {
    let line = mark(token, kind);
    log.lines().any(|candidate| candidate == line)
}

/// Строки журнала после отметки `kind`: версии машины при расхождении.
pub(super) fn after_mark(log: &str, token: &str, kind: &str) -> String {
    let line = mark(token, kind);
    log.lines()
        .skip_while(|candidate| *candidate != line)
        .skip(1)
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    #[test]
    fn a_word_is_quoted_for_sh_with_its_quotes_and_spaces() {
        assert_eq!(quote("a b"), "'a b'");
        assert_eq!(quote("it's"), "'it'\\''s'");
        let out = Command::new("sh")
            .args(["-c", &format!("printf %s {}", quote("a 'b' $x `y`\nz"))])
            .output()
            .expect("sh");
        assert_eq!(String::from_utf8_lossy(&out.stdout), "a 'b' $x `y`\nz");
    }

    #[test]
    fn the_cleared_pattern_names_the_local_prefixes_and_the_tier_variable() {
        assert_eq!(
            cleared_pattern(),
            "^-u (NEXTEST|__NEXTEST|GIT_|RUSTUP_TOOLCHAIN|DACC_COMMIT_TIER$)"
        );
    }

    #[test]
    fn a_mark_is_a_whole_line_with_the_token_of_this_run() {
        assert!(marked("dacc-remote:t1:tree\nrest", "t1", "tree"));
        assert!(marked("out\ndacc-remote:t1:tree\n", "t1", "tree"));
        assert!(!marked("dacc-remote:t1:tree\nrest", "t1", "versions"));
        assert!(!marked("dacc-remote:t1:tree\nrest", "t2", "tree"));
        assert!(!marked("x dacc-remote:t1:tree", "t1", "tree"));
        assert!(!marked("", "t1", "tree"));
        assert_eq!(
            after_mark(
                "a\ndacc-remote:t1:versions\nrustc 1\ncargo 2\n",
                "t1",
                "versions"
            ),
            "rustc 1\ncargo 2"
        );
    }

    #[test]
    fn the_run_on_the_machine_has_no_color_even_when_the_env_file_asks_for_it() {
        // Файл окружения машины подключается раньше окружения сборки: `always` из него не доходит
        // до cargo, журнал шага читают разборы калитки.
        let root = std::env::temp_dir().join(format!("dacc-remote-color-{}", std::process::id()));
        let tree = root.join("tree");
        let bin = root.join("bin");
        std::fs::create_dir_all(&tree).expect("дерево");
        std::fs::create_dir_all(&bin).expect("bin");
        std::fs::write(tree.join("a.txt"), "a").expect("файл дерева");
        let env_file = root.join("env.sh");
        std::fs::write(
            &env_file,
            "CARGO_TERM_COLOR=always; export CARGO_TERM_COLOR\n",
        )
        .expect("файл окружения");
        let cargo = bin.join("cargo");
        std::fs::write(
            &cargo,
            "#!/bin/sh\nif [ \"$1\" = probe ]; then echo \"color=$CARGO_TERM_COLOR\"; exit 0; fi\necho \"fake $*\"\n",
        )
        .expect("cargo");
        std::fs::set_permissions(&cargo, std::os::unix::fs::PermissionsExt::from_mode(0o755))
            .expect("права");
        let path = format!(
            "{}:{}",
            bin.display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let said = |script: &str| {
            let out = Command::new("sh")
                .args(["-c", script])
                .current_dir(&tree)
                .env("PATH", &path)
                .env_remove("RUSTUP_TOOLCHAIN")
                .output()
                .expect("sh");
            String::from_utf8_lossy(&out.stdout)
                .trim_end_matches('\n')
                .to_owned()
        };
        let versions = said(VERSIONS);
        let listing = said(LISTING);
        let out = Command::new("sh")
            .args(["-c", &inner(), "sh", "t1"])
            .args([&env_file, &tree, &root.join("target")])
            .args([&listing, &versions])
            .arg("probe")
            .env("PATH", &path)
            .output()
            .expect("сеанс");
        std::fs::remove_dir_all(&root).expect("уборка");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            "color=never\n",
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// Прогон под обёрткой, у которой стандартный ввод — труба; `command` — слова прогона.
    fn wrapped(command: &str) -> std::process::Child {
        Command::new("sh")
            .args(["-c", WRAPPER, "sh", "sh", "-c", command])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("обёртка")
    }

    fn alive(pid: &str) -> bool {
        Command::new("kill")
            .args(["-0", pid])
            .stderr(Stdio::null())
            .status()
            .expect("kill")
            .success()
    }

    #[test]
    fn the_end_of_standard_input_kills_the_long_run_and_the_exit_code_is_the_runs() {
        // Пока труба открыта, прогон идёт, и его код — код обёртки.
        let mut child = wrapped("exit 7");
        let held = child.stdin.take();
        assert_eq!(child.wait().expect("конец").code(), Some(7));
        drop(held);

        // Конец ввода убивает долгий прогон: обёртка выходит за срок, процесса нет.
        let mut child = wrapped("echo $$; exec sleep 30");
        let held = child.stdin.take();
        let mut pid = String::new();
        BufReader::new(child.stdout.take().expect("вывод"))
            .read_line(&mut pid)
            .expect("pid прогона");
        let pid = pid.trim();
        assert!(alive(pid), "прогон не стартовал");
        drop(held);
        let closed = Instant::now();
        child.wait().expect("конец обёртки");
        assert!(
            closed.elapsed() < Duration::from_secs(5),
            "обёртка ждала {:?}",
            closed.elapsed()
        );
        assert!(!alive(pid), "прогон пережил конец ввода");
    }
}
