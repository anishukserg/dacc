//! Скрипты шага тестов на назначенной машине (решение 85, работа w-remote-tests): тексты для `sh`,
//! экранирование слов и отметки отказов. Логика обмена — в `remote`.
//!
//! Команда на машине — одна ssh-сессия: обёртка ([`WRAPPER`]) держит прогон, внутри него под замком
//! каталога машины [`inner`] сверяет версии и перечень дерева и заменяется на `cargo nextest run`.
//! Отказ внутри сессии — строка-отметка первой в журнале и свой код выхода: код `nextest` с отметкой
//! первой строкой не спутать, она печатается раньше всего, что печатает cargo.

use super::runner::{NEXTEST_ENV, TREE_ENV};

/// Начало отметки: первая строка журнала сессии, когда её остановила сверка, а не прогон.
pub(super) const MARK: &str = "dacc-remote:";

/// Замок каталога машины занят дольше срока ожидания.
pub(super) const BUSY: (&str, i32) = ("busy", 98);
/// Перечень дерева на машине не равен перечню проверяемого дерева.
pub(super) const TREE: (&str, i32) = ("tree", 97);
/// Версии инструментов на машине не равны локальным; после отметки — версии машины.
pub(super) const VERSIONS_DIFFER: (&str, i32) = ("versions", 96);
/// Файл окружения `dacc.testEnv` не читается на машине.
pub(super) const ENV_FILE: (&str, i32) = ("env", 95);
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
/// sshd закрыл сессию) шлёт группе `TERM`, через 10 секунд — `KILL`. Без неё прогон на машине
/// пережил бы разрыв: у ssh без tty сигнала `SIGHUP` нет. Обычный конец прогона снимает сторожа;
/// код выхода обёртки — код прогона.
pub(super) const WRAPPER: &str = "exec 3<&0
setsid \"$@\" </dev/null 3<&- &
job=$!
setsid sh -c 'cat <&3 >/dev/null; kill -TERM -- \"-$1\" \"$1\"; sleep 10; kill -KILL -- \"-$1\" \"$1\"' sh \"$job\" 3<&3 >/dev/null 2>&1 &
guard=$!
wait \"$job\"
code=$?
kill -TERM -- \"-$guard\" \"$guard\" 2>/dev/null
exit \"$code\"";

/// Слово для `sh` одним словом: в одинарных кавычках, кавычка внутри — `'\''`.
pub(super) fn quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// Проба машины: каталоги есть, нужные программы на месте. Первая нехватка — выход [`MISSING`] и имя
/// программы строкой.
pub(super) fn probe(directories: &[&str]) -> String {
    let dirs: Vec<String> = directories.iter().map(|dir| quote(dir)).collect();
    format!(
        "mkdir -p {} || exit 1; for tool in flock setsid sha256sum find sort xargs cut rsync; do command -v \"$tool\" >/dev/null 2>&1 || {{ echo \"missing $tool\"; exit {MISSING}; }}; done",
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

/// Скрипт внутри обёртки. Слова: `$1` файл окружения (пусто — нет), `$2` дерево, `$3` каталог сборки,
/// `$4` ожидаемый хеш перечня, `$5` ожидаемые версии, `$6` файл замка, `$7` ожидание замка в
/// секундах; остальное — аргументы `cargo`. Порядок: замок, окружение машины, очистка, версии и
/// перечень в каталоге дерева, `exec cargo`.
pub(super) fn inner() -> String {
    format!(
        "env_file=$1; tree=$2; target=$3; want_list=$4; want_versions=$5; lock=$6; wait=$7
shift 7
mark() {{ printf '%s\\n' \"{MARK}$1\"; }}
exec 9>\"$lock\" || exit 1
flock -w \"$wait\" 9 || {{ mark {busy}; exit {busy_code}; }}
if [ -n \"$env_file\" ]; then
    [ -r \"$env_file\" ] || {{ mark {env}; exit {env_code}; }}
    . \"$env_file\"
fi
opts=$(env | sed -n 's/^\\([^= ]*\\)=.*/-u \\1/p' | grep -E {cleared})
clean() {{ env $opts \"$@\"; }}
RUSTUP_AUTO_INSTALL=0; CARGO_TARGET_DIR=$target; export RUSTUP_AUTO_INSTALL CARGO_TARGET_DIR
cd \"$tree\" || exit 1
have=$(clean sh -c {versions_script})
if [ \"$have\" != \"$want_versions\" ]; then mark {versions}; printf '%s\\n' \"$have\"; exit {versions_code}; fi
have=$(clean sh -c {listing_script})
if [ \"$have\" != \"$want_list\" ]; then mark {tree_mark}; exit {tree_code}; fi
exec env $opts cargo \"$@\"",
        busy = BUSY.0,
        busy_code = BUSY.1,
        env = ENV_FILE.0,
        env_code = ENV_FILE.1,
        cleared = quote(&cleared_pattern()),
        versions_script = quote(VERSIONS),
        listing_script = quote(LISTING),
        versions = VERSIONS_DIFFER.0,
        versions_code = VERSIONS_DIFFER.1,
        tree_mark = TREE.0,
        tree_code = TREE.1,
    )
}

/// Слова сессии, как их примет ssh одной строкой: обёртка, внутри неё `inner` и его слова.
pub(super) fn session(words: &[&str], cargo_args: &[String]) -> String {
    let mut line = format!("sh -c {} sh sh -c {} sh", quote(WRAPPER), quote(&inner()));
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

/// Отметка в журнале: первая строка называет отказ `kind`.
pub(super) fn marked(log: &str, kind: &str) -> bool {
    first_line(log).strip_prefix(MARK) == Some(kind)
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
    fn a_mark_is_the_first_line_only() {
        assert!(marked("dacc-remote:tree\nrest", "tree"));
        assert!(!marked("dacc-remote:tree\nrest", "versions"));
        assert!(!marked("   Compiling\ndacc-remote:tree", "tree"));
        assert!(!marked("", "tree"));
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
