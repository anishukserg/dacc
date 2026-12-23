//! Калитка коммита по решениям 8, 12, 13 и 15: один набор шагов и машинный
//! вердикт.
//!
//! ```text
//! cargo dacc gate [--repo <directory>] [--journal-only] [--full | --nightly] [--records-tier | --commit-tier] [--base <revision>] [--at <revision>] [--content-hash <hash>] [--format json|text] [<tree>]
//! ```
//!
//! Хук pre-commit передаёт выгруженное дерево коммита; без аргумента
//! проверяется рабочее дерево. Сборка идёт в `target/gate*` корня репозитория,
//! чтобы кэш переживал выгрузки; cargo запускается из самого дерева, чтобы
//! тулчейн брался из его `rust-toolchain.toml`.
//!
//! У каждого дерева свой каталог сборки (работы w-gate-target-isolation и
//! w-gate-tree-isolation): дерево коммита хука — в `target/gate`, рабочее дерево
//! (прогон без аргумента дерева или с корнем репозитория) — в `target/gate-tree`,
//! дерево приземления `work land` — в `target/gate-land` (`--build land`).
//! Явный `--build <суффикс>` главнее выбора по дереву. Два дерева в одном
//! каталоге имеют один хэш единицы, и свежесть решалась бы временами изменения
//! файлов разных деревьев: cargo объявил бы единицу `Fresh`, а тесты пошли бы
//! по бинарю чужого дерева — ложный проход дерева коммита, чей тест на честной
//! сборке падает, и ложный отказ дерева, зелёного на честной сборке. Остальные
//! каталоги получают суффикс поверх основного: `target/gate-<основной>-<шаг>`,
//! например `target/gate-land-attacks` и `target/gate-tree-attacks`.
//!
//! Прогон держит замок основного каталога сборки (`gate.lock` в нём, работа
//! w-attack-count-flake): журналы шагов и каталоги сборки общие, и второй прогон
//! над ними оставлял в журнале атак хвост первого — число прошедших атак на
//! неизменном дереве менялось. Второй прогон ждёт первого
//! (`DACC_GATE_LOCK_WAIT` секунд, по умолчанию как у коммита); журнал атак с
//! нарушенной структурой — отказ `attacks log is inconsistent`, а не число.
//!
//! Выгрузка дерева, на котором идёт прогон, тоже под замком (`dacc-export.lock`
//! в каталоге git, работа w-gate-export-lock): замок выгрузки берётся раньше
//! замка сборки и держится от выгрузки до конца прогона, чтобы два одновременных
//! прогона в одном каталоге git не подменили друг другу файлы. Порядок замков и
//! выбор места — в `export_lock`.
//!
//! Настройку (`dacc.toml`) калитка читает из проверяемого дерева, как
//! `Cargo.toml` и `deny.toml`: оттуда берутся каталог журнала, манифест крейта
//! документов, пол числа прошедших атакующих doctest и команда проекта
//! (решение 20).
//!
//! Шаги, от дешёвых к дорогим:
//!
//! 1. внешние имена — по локальному списку в каталоге git (решение 9); без
//!    списка шаг называется невыполненным, а не пройденным;
//! 2. относительные ссылки в markdown ведут в существующие файлы;
//! 3. журнал: файлы событий из HEAD не изменены и не удалены, приземления
//!    совпадают с историей git (решение 15); каждое новое приземление
//!    перепроверяется теми же функциями, что у `work land`: право landing и
//!    loosen исполнителя события, независимость проверки по радиусу, коммит
//!    в истории и с трейлером своей работы (w-gate-landing-recheck);
//! 4. директивы агентов: `AGENTS.md` дерева совпадает с выводом генератора
//!    `emit all` — та же сверка, что в `emit all --check`, но в самом процессе.
//!    Нет файла — шаг называется невыполненным;
//! 5. снимок рабочего пространства: `doc/workspace.tsv` совпадает со свежим
//!    порождением `emit workspace` (решение 56) — `cargo metadata` без сети из
//!    дерева, проекции `dacc.rules` и `dacc.allow` — с `emit rules`; нет файла — не выполнен;
//! 6. правила о форме дерева (решение 60): члены снимка проходят `dacc-rules`
//!    безусловно, а в корне не освобождённого члена стоит вызов `check_crate!(`.
//!    Нет `dacc.rules` или снимка — шаг называется невыполненным. Шаги 5 и 6 те же
//!    функции, что зовёт `cargo dacc rules` без остальных шагов (w-rules-command);
//! 7. заметки об обновлении: размеченные блоки Upgrade notes в `CHANGELOG.md`
//!    совпадают с порождением `emit changelog` из записей `upgrade!`
//!    (w-upgrade-notes-generated). Выпуск записей без блока и негодные метки —
//!    отказ `changelog-block`, устаревший блок — `changelog-stale`. Нет файла
//!    или меток — шаг называется невыполненным;
//! 8. срок заявок (решение 65): открытая заявка `intake!` со сроком раньше
//!    даты проверяемого коммита — отказ `intake-expired`. Дата — коммитера
//!    коммита `--at` (по умолчанию опора), не часы. Нет записей `intake` или
//!    даты — шаг называется невыполненным;
//! 9. уровни подсистем (решение 65): запись `level!` с невыполненным
//!    требованием своего уровня L1–L4 — отказ `level-unmet`. Требования
//!    кумулятивны, их таблица — [`crate::level::REQUIREMENTS`]; то, что
//!    инструмент проверить не умеет, отказывает. Нет записей `level!` — шаг
//!    называется невыполненным;
//! 10. команда проекта из `gate_command`, если она задана: заменяет шаги 11–13,
//!     16, 17 и 19 (решение 28). Её отказ — отказ калитки;
//! 11. форматирование — `cargo fmt --check`;
//! 12. clippy без предупреждений на всех целях;
//! 13. сборка всех целей с константными проверками реестров и тесты —
//!     `cargo nextest run` по всем целям всех членов без остановки на первом
//!     провале (решение 74). Настройка дерева `.config/nextest.toml` действует
//!     (группы тестов, сроки), но вердикт не меняет: шаг закрепляет повторы,
//!     фильтр по умолчанию, пустой набор тестов и уровни вывода флагами, а
//!     профиль и прочие переменные nextest — очисткой окружения. Ключ
//!     `commit_test_profile` (решение 84) сужает ярус коммита до профиля nextest:
//!     `--profile <имя>` вместо `--ignore-default-filter`, и вердикт называет
//!     не запущенное; `--full`, посадка, ярус записей и `gate_command` ключ не
//!     читают. Ключ `tests_floor` (с 1.2.0) — нижняя граница числа прошедших тестов из итога
//!     nextest: ниже неё шаг отказывает, и раннер или псевдоним в `.cargo/config.toml` дерева,
//!     не запускающий тесты, не проходит; пол сверяется на посадке, `gate --full` и в дереве без
//!     профиля; на ярусе коммита с профилем, на ярусе записей и при `gate_command` (шаг тестов
//!     заменён командой проекта, числа нет) он не сверяется, и вердикт это говорит.
//!     Без
//!     cargo-nextest калитка отказывает до первого шага cargo, на `cargo test`
//!     не откатывается. Клон может назначить тестовую машину (`dacc.testHost`,
//!     `dacc.testDir`, `dacc.testEnv` в локальной настройке git, решение 85): калитка
//!     с хешем содержимого — выгрузка — гонит этот шаг на ней по ssh (`remote`);
//! 14. сверка кодов ошибок работает: пробная атака с неверным кодом падает, с
//!     верным — проходит (решение 12);
//! 15. атаки — doctest со сверкой кодов под `RUSTC_BOOTSTRAP=1`, в отдельном
//!     каталоге сборки, с полом по числу прошедших; число берётся только из
//!     журнала, где у крейта один блок и строки сходятся с его итогом;
//! 16. документация без предупреждений и битых внутренних ссылок;
//! 17. сборка всех целей на минимальной версии из `rust-version`;
//! 18. проба сверки кодов и атаки на минимальной версии, с тем же полом;
//! 19. зависимости — политика `deny.toml` по сохранённой базе уязвимостей, без
//!     сети (решение 13).
//!
//! Команда проекта идёт до шагов cargo: дешёвые проверки DACC отказывают
//! первыми. Она заменяет форматирование, clippy, тесты, документацию, MSRV и
//! зависимости (шаги 11–13, 16, 17, 19); проба и атаки (14, 15, 18) остаются —
//! это ядро DACC, его не заменяет никакая команда проекта.
//!
//! С `--at <коммит>`, не равным опоре, шаг журнала судит записи журнала всех
//! коммитов диапазона `<опора>..<коммит>`, тронувших журнал, по одному: каждый —
//! как в хуке, от своего родителя (`journal_range`). Так `push-check` судит то, что
//! попало в историю мимо хука (`git commit --no-verify`), до того как оно уходит из
//! репозитория. Проверяемое дерево — дерево `--at`.
//!
//! С `--journal-only` — для коммита, дерево которого без журнала уже прошло
//! калитку, — выполняются шаги 1–3 и сборка крейта документов, где журнал
//! сворачивается; директивы, снимок, правила и команда проекта не проверяются:
//! коммит одного журнала их не меняет, а дерево без журнала прошло эти шаги.
//!
//! Три яруса. Без флагов исполняется ярус коммита (решение 33) — шаги 1–16;
//! `--full` добавляет полный ярус закрытия работы — шаги 17–19 (MSRV и
//! зависимости). Хук pre-commit исполняет ярус коммита, чтобы коммит был
//! дешёвым; полный ярус исполняет `work land` при приземлении работы, и его
//! доказательство несёт `msrv`.
//!
//! Добавочные шаги проекта (ADR-2026-082, `dacc.toml`: `extra_steps` и
//! `step_<имя>_command|tier|timeout|version|baseline`, `config::extra`) идут после
//! встроенных шагов яруса: ярус `commit` — в ярусе коммита и в `--full`, ярус
//! `land` — только с `--full`, ярус `nightly` — только с `--nightly`, и тогда
//! идут одни они. Команда проекта `gate_command` их не заменяет: они идут и после
//! неё. У шага свой тайм-аут (по истечении убивается вся группа его процессов) и
//! журнал `extra-<имя>.log` в каталоге журналов калитки; ответ калитки по шагу —
//! вердикт шага первой строкой и вывод не больше 8 КБ. Закреплённая версия
//! инструмента (`step_<имя>_version`) сверяется до шагов: вывод `--version`
//! обязан начинаться с неё. База (`step_<имя>_baseline`, `baseline`) — файл дерева со
//! строками `ключ<TAB>описание`: после успешного шага калитка сверяет по ключу
//! stdout шага с базой; новая строка — отказ, исчезнувшая — отказ только с `--full`
//! (её удаляет тот же коммит), база только сокращается (ручка ослабления у роста
//! файла), журнал `extra-<имя>.out` — stdout, `.log` — stderr. Встроенный счёт `N of M` не меняется, добавочные
//! шаги названы рядом: `GATE OK (16 of 16; extra 1 of 1; attacks 20)`; ночной прогон —
//! `GATE OK (nightly tier: 2 of 2; steps: a, b)`. Ярусы записей и журнала
//! добавочных шагов не исполняют.
//!
//! Ярус записей (ADR-2026-077, `records`) короче яруса коммита: коммит из одних
//! записей реестра и порождённого из них не менял код, поэтому проба кодов и
//! атаки не идут, а clippy, тесты nextest и документация идут по реестру и
//! крейтам рабочего пространства, зависящим от него (`records_graph`); шаги формы
//! и свежести (1–9) и форматирование те же. Его просит хук флагом
//! `--records-tier` и выбирает по путям коммита (`hooks::tier`); калитка
//! исполняет ярус, если может, иначе печатает причину и идёт ярусом коммита:
//! проект с `gate_command`, метаданные рабочего пространства не прочитаны,
//! реестр не член рабочего пространства либо зависимых нельзя определить.
//! `--commit-tier` главнее просьбы, `--full` и `--journal-only` ярус выключают.
//! Вердикт называет ярус: `GATE OK (records tier: N of M; checked: <пакеты>)`;
//! вердикты других ярусов не меняются.
//!
//! Отсутствующий инструмент — отказ шага, а не пропуск: `cargo-nextest` и
//! `cargo-deny` ставятся отдельно. Шаг без предмета проверки называется
//! невыполненным, а не пройденным.
//!
//! Код возврата: 0 — пройдено; 1 — шаг упал; 2 — ошибка запуска. Последняя
//! строка — `GATE OK (<n> of <m>; …)` или `GATE FAIL: <step>`; с
//! `--format json` — объект с полями `ok`, `passed`, `total`, `attacks`, `msrv`,
//! `msrv_attacks`, `skipped`, `extra_passed` и `extra_total` (только при добавочных
//! шагах; у яруса записей — `tier` и `packages` вместо атак),
//! либо `step` и `code` при отказе.

mod args;
mod attacks;
mod attacks_log;
mod baseline;
mod baseline_cycles;
mod baseline_dup_defs;
mod baseline_dupes;
#[cfg(test)]
mod baseline_test_tree;
mod build_lock;
pub(crate) mod call_scan;
mod cargo_steps;
pub(crate) mod debt_capacity;
mod export_lock;
mod extra;
mod floor;
pub(crate) mod freshness;
mod harness;
pub(crate) mod intake;
mod journal;
mod journal_bootstrap;
mod journal_executor;
mod journal_history;
mod journal_landing;
mod journal_range;
pub(crate) mod journal_self;
mod journal_through;
mod levels;
mod markdown;
mod probe;
mod records;
mod records_graph;
mod remote;
mod remote_script;
pub(crate) mod rules;
mod runner;
mod sequence;
pub(crate) mod steps;
mod sweep_hook;
mod timed;
mod tree;
mod verdict;
mod verdict_json;

use self::args::Args;
use self::runner::show_failure;
use self::tree::{relative, walk};
use self::verdict::{fail, start_fail};
use crate::code;
use crate::config::Config;
use crate::format::{self, Format};
use crate::{git, layout};
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) use self::export_lock::ExportLock;
pub use self::runner::{cargo_command, installed, read_lossy};
pub(crate) use self::runner::{run_logged, tree_command};
pub use self::tree::{
    has_external_name, lowercase_names, parse_boundary, read_external_names, scope_of, Boundary,
    Scope,
};
pub(crate) use self::verdict::Fail;
pub use self::verdict::{TestsCount, TestsProfile, Verdict};
pub(crate) use self::verdict_json::counts_from_json;

/// Число шагов полной калитки — длина таблицы предметов (решение 28, 59).
const DACC_TOTAL: usize = steps::STEPS.len();

/// Сколько стандартных шагов cargo заменяет команда проекта: форматирование,
/// clippy, тесты, документация, проверка MSRV, зависимости (решение 28).
const DELEGATED_STEPS: usize = 6;

/// Число шагов калитки журнала.
const JOURNAL_ONLY_TOTAL: usize = 4;

/// Сколько шагов полного яруса закрытия работы исполняет калитка поверх яруса
/// коммита: сборка на минимальной версии, атаки на ней и проверка зависимостей
/// (решение 33).
const FULL_TIER_STEPS: usize = 3;

/// `cargo dacc gate`.
pub fn run(args: &[OsString]) -> u8 {
    run_with_verdict(args).0
}

/// Один прогон калитки: аргументы, дерево, замок основного каталога сборки,
/// шаги. Замок держится до конца прогона: журналы шагов и каталоги сборки
/// общие, и второй прогон над ними оставлял в журнале хвост первого (работа
/// w-attack-count-flake).
fn execute(args: &[OsString]) -> Result<Verdict, Fail> {
    let gate = Gate::open(&Args::parse(args)?)?;
    let _lock = build_lock::acquire(&gate.target)?;
    let sweeper = gate.sweeper();
    let verdict = gate.check();
    // Чистка каталогов сборки при любом вердикте; её сбой вердикта не меняет (ADR-2026-086).
    sweeper.finish();
    verdict
}

/// Калитка с вердиктом: код возврата и последняя строка. Формат вывода — из
/// `--format`, по умолчанию человекочитаемый.
pub fn run_with_verdict(args: &[OsString]) -> (u8, String) {
    let format = format::scan(args);
    let outcome = execute(args);
    let (code, verdict) = match outcome {
        Ok(verdict) => {
            crate::outcome::data("gate", verdict.json());
            match format {
                Format::Text | Format::Xml => (0, verdict.text()),
                Format::Json => (0, verdict.json()),
            }
        }
        Err(fail) => {
            crate::outcome::failed(fail.refusal, &fail.step);
            match format {
                Format::Text | Format::Xml => {
                    // Исправление — перед вердиктом, вердикт остаётся последней строкой.
                    if let Some(line) = fail.fix_line() {
                        println!("{line}");
                    }
                    (fail.exit_code, fail.text())
                }
                Format::Json => (fail.exit_code, fail.json()),
            }
        }
    };
    // Структурная строка остаётся: хук pre-commit читает её у внешней калитки;
    // исход команды печатает `main` следом.
    println!("{verdict}");
    (code, verdict)
}

/// Аргументы полного яруса для приземления коммита `commit`, выгруженного в
/// `tree`: опора сверки журнала — родитель коммита, потому что журнал мог быть
/// дописан после него (работа w-land-older-commit). Сборка идёт в собственном
/// каталоге `target/gate-land`: коммит приземления и дерево коммита хука —
/// разные деревья, а общий каталог отдавал бы свежесть по временам файлов
/// двух деревьев (работа w-gate-target-isolation).
pub(crate) fn land_args(root: &Path, commit: &str, tree: &Path) -> Vec<OsString> {
    let mut args = vec![
        OsString::from("--repo"),
        root.as_os_str().to_owned(),
        OsString::from("--full"),
        OsString::from("--base"),
        OsString::from(format!("{commit}^")),
        // Сроки заявок судятся по дате самого приземляемого коммита.
        OsString::from("--at"),
        OsString::from(commit),
    ];
    // Хэш дерева без журнала нужен сверке приземлений `self`, которые внёс сам
    // коммит (ADR-2026-063): его нет в истории базы.
    let journal = Config::read_tree(root, commit).map(|config| config.journal_dir());
    if let Some(hash) = journal
        .ok()
        .and_then(|journal| crate::proof::content_hash(root, &journal, commit))
    {
        args.extend([OsString::from("--content-hash"), OsString::from(hash)]);
    }
    args.extend([
        OsString::from("--build"),
        OsString::from(layout::GATE_LAND_BUILD),
        tree.as_os_str().to_owned(),
    ]);
    args
}

/// Калитка для доказательства: код возврата, человекочитаемый вердикт и
/// структурный вердикт (решение 22), если калитка прошла. Печатает прозу на
/// stdout — структура уходит только возвратом. `show_fix` печатает перед
/// отказом строку `fix:`; приземление работы её не печатает: исправление
/// называет отказ самой команды.
pub fn run_for_proof(args: &[OsString], show_fix: bool) -> (u8, String, Option<Verdict>) {
    match execute(args) {
        Ok(verdict) => {
            let prose = verdict.text();
            println!("{prose}");
            (0, prose, Some(verdict))
        }
        Err(fail) => {
            if let Some(line) = fail.fix_line().filter(|_| show_fix) {
                println!("{line}");
            }
            let prose = fail.text();
            println!("{prose}");
            (fail.exit_code, prose, None)
        }
    }
}

/// Записи журнала коммитов диапазона `range` (аргументы `rev-list`), судимые
/// коммит за коммитом без проверяемого дерева: `cargo dacc push-check` вызывает её для
/// диапазона отправки (работа w-gate-landing-recheck). Отказы — строки
/// с кодом причины; пусто — принято или диапазон не тронул журнал.
pub(crate) fn recheck_range(repo: &git::Repo, range: Vec<String>, tip: &str) -> Vec<String> {
    if range.is_empty() {
        return Vec::new();
    }
    let gate = Gate {
        root: repo.root.clone(),
        tree: repo.root.clone(),
        base: "HEAD".to_owned(),
        at: tip.to_owned(),
        git_dir: repo.git_dir.clone(),
        common_dir: repo.common_dir.clone(),
        target: repo.root.clone(),
        config: repo.config.clone(),
        journal_only: true,
        full: false,
        nightly: false,
        records: false,
        content_hash: None,
        range,
        step: None,
        through: journal_through::Cached::default(),
        passed: 0,
        skipped: Vec::new(),
        built: sweep_hook::Built::default(),
    };
    gate.journal_checks(&[]).lines()
}

#[derive(Clone)]
struct Gate {
    root: PathBuf,
    tree: PathBuf,
    /// Опора сверки дописывания журнала: HEAD или `--base`.
    base: String,
    /// Коммит, чья дата коммитера судит сроки заявок: `--at`, иначе опора.
    at: String,
    git_dir: PathBuf,
    common_dir: PathBuf,
    target: PathBuf,
    config: Config,
    journal_only: bool,
    full: bool,
    /// Ночной прогон (`--nightly`): только ночные добавочные шаги проекта.
    nightly: bool,
    /// Ярус записей просят и он разрешён (`Args::records`); исполнит ли его
    /// калитка, решает `records_packages` после дешёвых шагов.
    records: bool,
    /// Хэш дерева без журнала проверяемого дерева, если вызывающий его знает.
    content_hash: Option<String>,
    /// Аргументы `rev-list`, выбирающие коммиты диапазона, чьи записи журнала
    /// судит шаг журнала коммит за коммитом: `<опора>..<--at>`, если `--at`
    /// назван и не равен опоре; пусто — диапазона нет, и журнал судится одним
    /// шагом от опоры (`journal_range`).
    range: Vec<String>,
    /// Коммит диапазона, чьи записи судит этот вид калитки: приземление `self`
    /// в нём — этот коммит, а не коммит, который создаётся.
    step: Option<String>,
    /// Граница привязки ревью вершины `at`, вычисленная один раз за прогон
    /// (`journal_through`).
    through: journal_through::Cached,
    passed: usize,
    skipped: Vec<&'static str>,
    /// Каталоги сборки с JSON-сборкой dacc в этом прогоне; общая ячейка копий (`sweep_hook`).
    built: sweep_hook::Built,
}

impl Gate {
    fn open(args: &Args) -> Result<Gate, Fail> {
        let start = args.repo.as_deref().unwrap_or(Path::new("."));
        let repo = git::Repo::discover(start).map_err(|problem| start_fail(problem.reason))?;
        let tree = args.tree.clone().unwrap_or_else(|| repo.root.clone());
        let tree = fs::canonicalize(&tree)
            .map_err(|_| start_fail(format!("no directory {}", tree.display())))?;
        // Настройка — из проверяемого дерева, как Cargo.toml и deny.toml: иначе
        // правка настройки в рабочей копии меняла бы вердикт для чужого дерева
        // (решение 20).
        let config = Config::read_dir(&tree).map_err(start_fail)?;
        // Сверка версии инструмента с деревом (ADR-2026-048, работа
        // w-tool-version-check): расхождение — отказ до шагов.
        if let Some(problem) = crate::version::drift(&tree) {
            return Err(Fail {
                step: problem,
                refusal: code::TOOL_VERSION_DRIFT,
                exit_code: 2,
            });
        }
        // Рабочее дерево — своё место сборки (работа w-gate-tree-isolation):
        // явный `--build` главнее, остальные деревья остаются в `target/gate`.
        let working = fs::canonicalize(&repo.root).is_ok_and(|root| root == tree);
        let build = args
            .build
            .as_deref()
            .or(working.then_some(layout::GATE_TREE_BUILD));
        let target = match build {
            Some(suffix) => repo.root.join(format!("{}-{suffix}", layout::GATE_TARGET)),
            None => repo.root.join(layout::GATE_TARGET),
        };
        fs::create_dir_all(&target)
            .map_err(|_| start_fail(format!("cannot create {}", target.display())))?;
        Ok(Gate {
            root: repo.root,
            tree,
            base: args.base.clone().unwrap_or_else(|| "HEAD".to_owned()),
            at: args
                .at
                .clone()
                .or_else(|| args.base.clone())
                .unwrap_or_else(|| "HEAD".to_owned()),
            git_dir: repo.git_dir,
            common_dir: repo.common_dir,
            target,
            config,
            journal_only: args.journal_only,
            full: args.full,
            nightly: args.nightly,
            records: args.records(),
            content_hash: args.content_hash.clone(),
            range: match (&args.base, &args.at) {
                (base, Some(at)) if base.as_ref() != Some(at) => {
                    vec![format!("{}..{at}", base.as_deref().unwrap_or("HEAD"))]
                }
                _ => Vec::new(),
            },
            step: None,
            through: journal_through::Cached::default(),
            passed: 0,
            skipped: Vec::new(),
            built: sweep_hook::Built::default(),
        })
    }
}
