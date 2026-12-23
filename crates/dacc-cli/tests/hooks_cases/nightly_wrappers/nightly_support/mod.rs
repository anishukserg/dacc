//! Общее для тестов обёрток ночного яруса: подставные `cargo` и `rustc`, каталог
//! сценария, запуск обёртки в дереве.

use dacc_core::test_helpers::ScenarioDir;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MUTANTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/nightly/mutants");
pub const COVERAGE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/nightly/coverage");

/// Подставной `cargo`: записывает argv, CARGO_TARGET_DIR и RUSTC_WORKSPACE_WRAPPER (`wrapper`;
/// `unset`, если переменной нет) в файлы рядом с собой,
/// на `--list` (вызов `mutants-list`) печатает FAKE_LIST строк и выходит с кодом FAKE_LIST_CODE,
/// кладёт в каталог `--output` файлы исходов (число строк — из FAKE_CAUGHT,
/// FAKE_MISSED, FAKE_TIMEOUT, FAKE_UNVIABLE) и выходит с кодом FAKE_CODE; прогон
/// покрытия печатает FAKE_NEXTEST_OUT, ждёт файл FAKE_GO (до 5 с) и называет, дождался ли, спит FAKE_HANG секунд, отчёт — таблицу
/// с итоговой строкой TOTAL.
const FAKE_CARGO: &str = r#"#!/bin/sh
here=$(dirname "$0")
sub=$1
shift
if [ "$1" = --version ]; then
    echo "cargo-$sub 0.0.0"
    exit 0
fi
call=$sub
[ "$sub" = llvm-cov ] && call=$sub-$1
for word in "$@"; do
    [ "$word" = --list ] && call=$sub-list
done
printf '%s\n' "$sub" "$@" > "$here/argv-$call"
echo "${CARGO_TARGET_DIR-unset}" > "$here/target"
echo "${RUSTC_WORKSPACE_WRAPPER-unset}" > "$here/wrapper"
lines() {
    i=0
    while [ "$i" -lt "$1" ]; do
        echo "m$i"
        i=$((i + 1))
    done
}
if [ "$call" = mutants-list ]; then
    lines "${FAKE_LIST:-0}"
    exit "${FAKE_LIST_CODE:-0}"
fi
case $sub in
mutants)
    while [ $# -gt 0 ]; do
        [ "$1" = --output ] && out=$2
        shift
    done
    mkdir -p "$out/mutants.out"
    lines "${FAKE_CAUGHT:-0}" > "$out/mutants.out/caught.txt"
    lines "${FAKE_MISSED:-0}" > "$out/mutants.out/missed.txt"
    lines "${FAKE_TIMEOUT:-0}" > "$out/mutants.out/timeout.txt"
    [ "${FAKE_UNVIABLE:-0}" -gt 0 ] && lines "$FAKE_UNVIABLE" > "$out/mutants.out/unviable.txt"
    exit "${FAKE_CODE:-0}"
    ;;
llvm-cov)
    if [ "$1" = nextest ]; then
        [ -n "${FAKE_NEXTEST_OUT:-}" ] && printf '%s\n' "$FAKE_NEXTEST_OUT"
        if [ -n "${FAKE_GO:-}" ]; then
            i=0
            while [ ! -f "$FAKE_GO" ] && [ "$i" -lt 50 ]; do
                sleep 0.1
                i=$((i + 1))
            done
            if [ -f "$FAKE_GO" ]; then echo got-go; else echo no-go; fi
        fi
        [ -n "${FAKE_HANG:-}" ] && sleep "$FAKE_HANG"
        exit "${FAKE_CODE:-0}"
    fi
    if [ -n "${FAKE_STRAY:-}" ] && [ -f "$FAKE_STRAY" ]; then
        echo "warning: $FAKE_STRAY: raw profile version mismatch: Profile uses raw profile format version = 10; expected version = 11"
        echo 'error: no profile can be merged'
        exit 1
    fi
    echo 'Filename   Regions  Missed Regions  Cover  Functions  Missed Functions  Executed  Lines  Missed Lines  Cover  Branches  Missed Branches  Cover'
    echo 'a.rs       10  1  90.00%  5  1  80.00%  20  4  80.00%  0  0  -'
    [ -z "${FAKE_NO_TOTAL:-}" ] && echo 'TOTAL      200  50  75.00%  40  8  80.00%  1000  250  75.00%  0  0  -'
    exit 0
    ;;
esac
"#;

/// Подставной `rustc`: `--print sysroot` называет каталог из FAKE_SYSROOT.
const FAKE_RUSTC: &str = "#!/bin/sh
echo \"$FAKE_SYSROOT\"
";

/// Каталог сценария: подставные программы, дерево с rust-toolchain.toml, результат.
pub struct Case {
    pub dir: ScenarioDir,
}

impl Case {
    pub fn new(name: &str) -> Case {
        let dir = dacc_core::target_scenario_dir!(&format!("cli-nightly-{name}"));
        for sub in ["bin", "tree", "sysroot"] {
            fs::create_dir_all(dir.join(sub)).expect("каталог сценария");
        }
        let case = Case { dir };
        case.fake("cargo", FAKE_CARGO);
        case.fake("rustc", FAKE_RUSTC);
        fs::write(
            case.dir.join("tree/rust-toolchain.toml"),
            "[toolchain]\nchannel = \"1.2.3\"\ncomponents = [\"rustfmt\"]\n",
        )
        .expect("rust-toolchain.toml");
        case
    }

    /// Подставная программа в PATH сценария.
    pub fn fake(&self, name: &str, text: &str) {
        let path = self.dir.join("bin").join(name);
        fs::write(&path, text).expect("подставная программа");
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("права");
    }

    /// Дерево проверки: рабочий каталог обёртки.
    pub fn tree(&self) -> PathBuf {
        self.dir.join("tree")
    }

    /// Запись подставного cargo: argv вызова `<подкоманда>-<первое слово>` (первая строка —
    /// подкоманда) и CARGO_TARGET_DIR последнего вызова.
    pub fn argv(&self, call: &str) -> Option<Vec<String>> {
        let text = fs::read_to_string(self.dir.join("bin").join(format!("argv-{call}"))).ok()?;
        Some(text.lines().map(str::to_owned).collect())
    }

    pub fn target(&self) -> String {
        self.recorded("target")
    }

    /// RUSTC_WORKSPACE_WRAPPER последнего вызова: `unset` — переменной нет, пусто — задана пустой.
    pub fn wrapper(&self) -> String {
        self.recorded("wrapper")
    }

    fn recorded(&self, name: &str) -> String {
        fs::read_to_string(self.dir.join("bin").join(name))
            .expect("cargo не вызван")
            .trim()
            .to_owned()
    }

    /// Положить компонент llvm-tools-preview в подставной sysroot.
    pub fn install_llvm_tools(&self) {
        let bin = self
            .dir
            .join("sysroot/lib/rustlib/x86_64-unknown-linux-gnu/bin");
        fs::create_dir_all(&bin).expect("каталог компонента");
        fs::write(bin.join("llvm-profdata"), "").expect("llvm-profdata");
    }

    /// Обёртка в дереве: PATH с подставными программами впереди, CARGO_TARGET_DIR
    /// калитки задан, результат мутаций — в каталоге сценария.
    pub fn command(&self, wrapper: &str, args: &[&str], env: &[(&str, &str)]) -> Command {
        let path = format!(
            "{}:{}",
            self.dir.join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        let mut command = Command::new(wrapper);
        command
            .args(args)
            .current_dir(self.tree())
            .env("PATH", path)
            .env("CARGO_TARGET_DIR", "/gate/target")
            .env("DACC_NIGHTLY_OUT", self.dir.join("out"))
            .env("TMPDIR", self.dir.path())
            .env("FAKE_SYSROOT", self.dir.join("sysroot"))
            .envs(env.iter().copied());
        // Хук коммита зовёт тесты с этими переменными: они увели бы git сценария в чужое дерево.
        for var in ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE"] {
            command.env_remove(var);
        }
        command
    }

    pub fn run(&self, wrapper: &str, args: &[&str], env: &[(&str, &str)]) -> (i32, String, String) {
        let output = self
            .command(wrapper, args, env)
            .output()
            .expect("обёртка не запущена");
        (
            output.status.code().expect("обёртка убита сигналом"),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    }
}

/// Секунды с начала эпохи по часам машины.
pub fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("часы")
        .as_secs()
}

pub fn last_line(text: &str) -> &str {
    text.lines().last().unwrap_or_default()
}

/// Каталоги членов рабочего пространства из `members` корневого Cargo.toml; `dir/*` — каталоги
/// с манифестом внутри `dir`.
pub fn workspace_members() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = fs::read_to_string(root.join("Cargo.toml")).expect("корневой Cargo.toml");
    let list = text
        .split_once("members")
        .and_then(|(_, rest)| rest.split_once('['))
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(list, _)| list)
        .expect("в корневом Cargo.toml нет members");
    let mut dirs = Vec::new();
    for entry in list.split('"').skip(1).step_by(2) {
        match entry.strip_suffix("/*") {
            Some(parent) => dirs.extend(
                fs::read_dir(root.join(parent))
                    .expect("каталог членов")
                    .flatten()
                    .map(|sub| sub.path())
                    .filter(|path| path.join("Cargo.toml").is_file()),
            ),
            None => dirs.push(root.join(entry)),
        }
    }
    assert!(!dirs.is_empty(), "членов рабочего пространства нет");
    dirs
}

/// Имя пакета члена: первая строка `name = "…"` его Cargo.toml.
pub fn package_name(member: &Path) -> String {
    let text = fs::read_to_string(member.join("Cargo.toml")).expect("Cargo.toml члена");
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with("name") && l.contains('='))
        .expect("в Cargo.toml нет name");
    line.split('"').nth(1).expect("имя в кавычках").to_owned()
}

/// Тестовых бинарей у члена: `tests/*.rs`, `tests/*/main.rs` и один на модульные тесты в `src`
/// (файл с `#[test]` или `#[cfg(test)]`).
pub fn test_binaries(member: &Path) -> usize {
    let integration = fs::read_dir(member.join("tests")).map_or(0, |files| {
        files
            .flatten()
            .filter(|f| {
                let path = f.path();
                path.extension().is_some_and(|e| e == "rs") || path.join("main.rs").is_file()
            })
            .count()
    });
    integration.saturating_add(usize::from(has_unit_tests(&member.join("src"))))
}

/// Есть ли под `dir` исходник с `#[test]` или `#[cfg(test)]`.
fn has_unit_tests(dir: &Path) -> bool {
    fs::read_dir(dir).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            let path = entry.path();
            if path.is_dir() {
                return has_unit_tests(&path);
            }
            path.extension().is_some_and(|e| e == "rs")
                && fs::read_to_string(&path)
                    .is_ok_and(|text| text.contains("#[test]") || text.contains("#[cfg(test)]"))
        })
    })
}
