//! Добавочные шаги калитки в `dacc.toml` (ADR-2026-082, работа
//! w-gate-extra-steps): команды проекта по ярусам commit, land и nightly.
//!
//! Файл — плоское подмножество TOML без таблиц, ключ не повторяется, поэтому
//! шаги записываются семейством плоских ключей: список имён `extra_steps` и
//! `step_<имя>_command`, `step_<имя>_tier`, `step_<имя>_timeout`,
//! `step_<имя>_version`, `step_<имя>_baseline`, `step_<имя>_adapter`. Имя входит в ключ (буквы a-z, цифры и `_`, с буквы);
//! разбор отказывает на шаге без команды или яруса, ключе шага вне списка,
//! неизвестном ярусе и тайм-ауте, который не число.
//!
//! База `step_<имя>_baseline` — путь файла дерева со строками `ключ<TAB>описание`, с которыми
//! калитка сверяет stdout шага (`gate/baseline.rs`); путь — как в `quality_baselines`, один и
//! файлом: сверка без файла нечего читать.
//!
//! Адаптер `step_<имя>_adapter = "cargo-metadata"` (работа w-transitive-deps-baseline) строит
//! строки базы из stdout шага `cargo metadata --format-version 1`, а не читает его построчно;
//! адаптер `cargo-dupes` (работа w-gate-dupes) — из stdout и stderr шага `cargo dupes --format
//! json`; адаптер `rustqual-cycles` (работа w-gate-cycles) — из stdout скрипта `tools/gate/cycles` и
//! его stderr; адаптер `find-dup-defs` (работа w-gate-dup-defs) — из stdout и stderr шага `find-dup-defs --json`,
//! и только он читает код выхода 1 (есть ERROR) как отчёт. Адаптер требует `step_<имя>_baseline`, потому что stdout читается только у шага с базой.
//!
//! Тайм-аут `step_<имя>_timeout` (и убитая калитка) достаёт только группу
//! процессов шага: процесс, ушедший из неё (`setsid`, своя группа), остаётся.

use super::values::{command, protected_paths};

/// Суффиксы ключей шага; имя шага — всё, что между `step_` и суффиксом.
const SUFFIXES: [&str; 6] = [
    "_command",
    "_tier",
    "_timeout",
    "_version",
    "_baseline",
    "_adapter",
];

/// Ярус добавочного шага. Порядок — от короткого яруса к длинному: понижение
/// яруса (шаг идёт реже) — ослабление.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StepTier {
    /// Ярус коммита (и приземления: ярус land включает commit).
    Commit,
    /// Ярус приземления, `--full`.
    Land,
    /// Ночной ярус, только по флагу `--nightly`.
    Nightly,
}

impl StepTier {
    /// Слово яруса в `dacc.toml`.
    pub fn word(self) -> &'static str {
        match self {
            StepTier::Commit => "commit",
            StepTier::Land => "land",
            StepTier::Nightly => "nightly",
        }
    }
}

/// Встроенный адаптер вывода шага с базой: переводит stdout шага в строки базы вместо
/// построчного чтения `ключ<TAB>описание`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Adapter {
    /// stdout `cargo metadata --format-version 1`: транзитивные сторонние зависимости.
    CargoMetadata,
    /// stdout `cargo dupes --format json` и его stderr: точные группы дублей (работа w-gate-dupes).
    CargoDupes,
    /// stdout скрипта шага `cycles` (документы `{"member", "report"}` вывода `rustqual --json`) и
    /// его stderr: модули в циклах (работа w-gate-cycles).
    RustqualCycles,
    /// stdout `find-dup-defs --json` и его stderr: члены кластеров уровня ERROR (работа w-gate-dup-defs).
    FindDupDefs,
}

impl Adapter {
    /// Слово адаптера в `dacc.toml`.
    pub fn word(self) -> &'static str {
        match self {
            Adapter::CargoMetadata => "cargo-metadata",
            Adapter::CargoDupes => "cargo-dupes",
            Adapter::RustqualCycles => "rustqual-cycles",
            Adapter::FindDupDefs => "find-dup-defs",
        }
    }

    /// Коды выхода шага, которые адаптер читает как отчёт, а не как отказ шага: `find-dup-defs`
    /// выходит с 1, когда в выводе есть ERROR, и судит его адаптер. Нуль — успех всегда; иной
    /// ненулевой код — отказ шага у каждого адаптера, кроме названных здесь.
    pub fn report_codes(self) -> &'static [i32] {
        match self {
            Adapter::FindDupDefs => &[1],
            Adapter::CargoMetadata | Adapter::CargoDupes | Adapter::RustqualCycles => &[],
        }
    }

    /// Код выхода `code` — отчёт адаптера.
    pub fn reports_code(self, code: i32) -> bool {
        self.report_codes().contains(&code)
    }

    /// Все адаптеры: по ним ищется слово и строится текст отказа.
    const ALL: [Adapter; 4] = [
        Adapter::CargoMetadata,
        Adapter::CargoDupes,
        Adapter::RustqualCycles,
        Adapter::FindDupDefs,
    ];

    /// Адаптер по слову ключа; `None` — слово незнакомо.
    fn from_word(word: &str) -> Option<Adapter> {
        Adapter::ALL
            .into_iter()
            .find(|adapter| adapter.word() == word)
    }

    /// Слова всех адаптеров в обратных кавычках через ` or `.
    fn words() -> String {
        Adapter::ALL
            .map(|adapter| format!("`{}`", adapter.word()))
            .join(" or ")
    }
}

/// Добавочный шаг: имя, команда без оболочки, ярус, тайм-аут, закреплённая
/// версия инструмента, файл базы и адаптер её строк.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraStep {
    /// Имя шага: часть ключей и имя журнала `extra-<имя>.log`.
    pub name: String,
    /// Программа и аргументы.
    pub command: Vec<String>,
    /// Ярус, в котором шаг идёт.
    pub tier: StepTier,
    /// Тайм-аут в секундах; `None` — без предела.
    pub timeout: Option<u64>,
    /// Строка, с которой должен начинаться вывод `--version` инструмента шага;
    /// `None` — версия не закреплена.
    pub version: Option<String>,
    /// Путь файла базы от корня дерева: строки `ключ<TAB>описание`, с которыми
    /// калитка сверяет stdout шага; `None` — вывод шага не сверяется.
    pub baseline: Option<String>,
    /// Адаптер строк базы; `None` — stdout читается построчно. Только у шага с базой.
    pub adapter: Option<Adapter>,
}

impl ExtraStep {
    /// Идёт ли шаг в прогоне: ночной прогон — только ночные шаги, остальные
    /// прогоны — ярус commit всегда и ярус land с `--full`.
    pub fn runs(&self, full: bool, nightly: bool) -> bool {
        match self.tier {
            StepTier::Nightly => nightly,
            StepTier::Land => full && !nightly,
            StepTier::Commit => !nightly,
        }
    }

    /// Выход шага с кодом `code` — отчёт, который судит адаптер его базы, а не отказ шага.
    pub fn reports_code(&self, code: i32) -> bool {
        self.adapter
            .is_some_and(|adapter| adapter.reports_code(code))
    }
}

/// Шаги из списка имён и ключей `step_*`, как они стоят в файле.
pub(super) fn assemble(
    list: Option<&str>,
    keys: &[(String, String)],
) -> Result<Vec<ExtraStep>, String> {
    let mut names: Vec<&str> = Vec::new();
    for name in list.unwrap_or_default().split_whitespace() {
        if !valid_name(name) {
            return Err(format!(
                "key `extra_steps`: step name `{name}` takes lowercase Latin letters, digits and `_`, starting with a letter"
            ));
        }
        if names.contains(&name) {
            return Err(format!("key `extra_steps`: step `{name}` is named twice"));
        }
        names.push(name);
    }
    for (key, _) in keys {
        let name = split_key(key)
            .ok_or_else(|| format!("unknown key `{key}`"))?
            .0;
        if !names.contains(&name) {
            return Err(format!(
                "key `{key}` names step `{name}` that is not in `extra_steps`"
            ));
        }
    }
    names.iter().map(|name| step(name, keys)).collect()
}

/// Имя шага и суффикс ключа `step_<имя><суффикс>`.
fn split_key(key: &str) -> Option<(&str, &'static str)> {
    let rest = key.strip_prefix("step_")?;
    SUFFIXES
        .iter()
        .find_map(|suffix| Some((rest.strip_suffix(suffix)?, *suffix)))
        .filter(|(name, _)| !name.is_empty())
}

fn valid_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|b| b.is_ascii_lowercase())
        && bytes.all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Один шаг из его ключей.
fn step(name: &str, keys: &[(String, String)]) -> Result<ExtraStep, String> {
    let value = |suffix: &str| {
        let key = format!("step_{name}{suffix}");
        keys.iter()
            .find(|(candidate, _)| *candidate == key)
            .map(|(_, value)| (key, value.as_str()))
    };
    let (key, words) = value("_command")
        .ok_or_else(|| format!("step `{name}` has no key `step_{name}_command`"))?;
    // Оболочки нет: кавычки не группируют слова, а стали бы частью аргумента —
    // отказ вместо тихого распада `sh -c 'a b'` на куски.
    if words.contains(['\'', '"']) {
        return Err(format!(
            "step {name}: quotes are not supported in {key}; put the command in a script"
        ));
    }
    let command = command(&key, words)?;
    let (key, word) =
        value("_tier").ok_or_else(|| format!("step `{name}` has no key `step_{name}_tier`"))?;
    let tier = match word {
        "commit" => StepTier::Commit,
        "land" => StepTier::Land,
        "nightly" => StepTier::Nightly,
        _ => {
            return Err(format!(
                "key `{key}` takes `commit`, `land` or `nightly`, not `{word}`"
            ))
        }
    };
    let timeout = match value("_timeout") {
        Some((key, word)) => match word.parse::<u64>() {
            Ok(seconds) if seconds > 0 => Some(seconds),
            _ => {
                return Err(format!(
                    "key `{key}` takes a number of seconds above zero, not `{word}`; a valid entry is `600`"
                ))
            }
        },
        None => None,
    };
    let version = value("_version").map(|(_, word)| word.to_owned());
    let baseline = value("_baseline")
        .map(|(key, word)| baseline_path(&key, word))
        .transpose()?;
    let adapter = value("_adapter")
        .map(|(key, word)| {
            if baseline.is_none() {
                return Err(format!(
                    "key `{key}` needs `step_{name}_baseline`: the output of a step is read only when it has a baseline"
                ));
            }
            Adapter::from_word(word).ok_or_else(|| {
                format!("key `{key}` takes {}, not `{word}`", Adapter::words())
            })
        })
        .transpose()?;
    Ok(ExtraStep {
        name: name.to_owned(),
        command,
        tier,
        timeout,
        version,
        baseline,
        adapter,
    })
}

/// Путь базы: один файл дерева, разбор — как у `quality_baselines`.
fn baseline_path(key: &str, word: &str) -> Result<String, String> {
    let example = "tools/baseline.txt";
    match protected_paths(key, word, example)?.as_slice() {
        [path] if !path.ends_with('/') => Ok(path.clone()),
        _ => Err(format!(
            "key `{key}` takes one file path from the repository root, not `{word}`; a valid entry is `{example}`"
        )),
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;

    fn parse(text: &str) -> Result<Config, String> {
        Config::parse(text)
    }

    #[test]
    fn the_key_family_makes_steps() {
        let config = parse(concat!(
            "extra_steps = \"cov mutants2\"\n",
            "step_cov_command = \"cargo llvm-cov nextest\"\n",
            "step_cov_tier = \"nightly\"\n",
            "step_cov_timeout = \"7200\"\n",
            "step_cov_version = \"cargo-llvm-cov 0.6\"\n",
            "step_cov_baseline = \"tools/cov-baseline.txt\"\n",
            "step_cov_adapter = \"cargo-metadata\"\n",
            "step_mutants2_command = \"sh check.sh\"\n",
            "step_mutants2_tier = \"commit\"\n",
        ))
        .expect("шаги разобраны");
        let [cov, other] = config.extra_steps.as_slice() else {
            panic!("два шага: {:?}", config.extra_steps);
        };
        assert_eq!(cov.name, "cov");
        assert_eq!(cov.command, ["cargo", "llvm-cov", "nextest"]);
        assert_eq!(cov.tier, super::StepTier::Nightly);
        assert_eq!(cov.timeout, Some(7200));
        assert_eq!(cov.version.as_deref(), Some("cargo-llvm-cov 0.6"));
        assert_eq!(other.tier, super::StepTier::Commit);
        assert_eq!(cov.baseline.as_deref(), Some("tools/cov-baseline.txt"));
        assert_eq!(cov.adapter, Some(super::Adapter::CargoMetadata));
        assert_eq!(
            (
                other.timeout,
                other.version.as_deref(),
                other.baseline.as_deref(),
                other.adapter
            ),
            (None, None, None, None)
        );
        assert!(Config::default().extra_steps.is_empty());
    }

    #[test]
    fn only_the_find_dup_defs_adapter_reads_exit_code_one_as_a_report() {
        for adapter in super::Adapter::ALL {
            let report = adapter == super::Adapter::FindDupDefs;
            assert_eq!(adapter.reports_code(1), report, "{}", adapter.word());
            for code in [0, 2, 3, 101, -1] {
                assert!(!adapter.reports_code(code), "{} {code}", adapter.word());
            }
        }
    }

    #[test]
    fn every_adapter_word_is_read_back_from_a_key() {
        for adapter in super::Adapter::ALL {
            let text = format!(
                "extra_steps = \"a\"\nstep_a_command = \"true\"\nstep_a_tier = \"commit\"\nstep_a_baseline = \"a.txt\"\nstep_a_adapter = \"{}\"\n",
                adapter.word()
            );
            let config = parse(&text).expect("слово адаптера принято");
            assert_eq!(config.extra_steps[0].adapter, Some(adapter), "{text}");
        }
    }

    #[test]
    fn an_inconsistent_family_is_refused_with_a_clear_line() {
        let ok = "step_a_command = \"true\"\nstep_a_tier = \"commit\"\n";
        for (text, expected) in [
            (
                "extra_steps = \"a\"\nstep_a_tier = \"commit\"\n".to_owned(),
                "step `a` has no key `step_a_command`",
            ),
            (
                "extra_steps = \"a\"\nstep_a_command = \"true\"\n".to_owned(),
                "step `a` has no key `step_a_tier`",
            ),
            (
                format!("extra_steps = \"a\"\n{ok}step_b_command = \"true\"\n"),
                "key `step_b_command` names step `b` that is not in `extra_steps`",
            ),
            (
                ok.to_owned(),
                "key `step_a_command` names step `a` that is not in `extra_steps`",
            ),
            (
                "extra_steps = \"a\"\nstep_a_command = \"true\"\nstep_a_tier = \"daily\"\n"
                    .to_owned(),
                "key `step_a_tier` takes `commit`, `land` or `nightly`, not `daily`",
            ),
            (
                format!("extra_steps = \"a\"\n{ok}step_a_timeout = \"soon\"\n"),
                "key `step_a_timeout` takes a number of seconds above zero",
            ),
            (
                format!("extra_steps = \"a\"\n{ok}step_a_timeout = \"0\"\n"),
                "key `step_a_timeout` takes a number of seconds above zero",
            ),
            (
                format!("extra_steps = \"a\"\n{ok}step_a_color = \"red\"\n"),
                "unknown key `step_a_color`",
            ),
            (
                "extra_steps = \"A\"\n".to_owned(),
                "step name `A` takes lowercase",
            ),
            (
                "extra_steps = \"a a\"\n".to_owned(),
                "step `a` is named twice",
            ),
            (
                "extra_steps = \"a\"\nstep_a_command = \"sh -c 'echo a b'\"\nstep_a_tier = \"commit\"\n"
                    .to_owned(),
                "step a: quotes are not supported in step_a_command; put the command in a script",
            ),
            (
                "extra_steps = \"a\"\nstep_a_command = \"sh -c \\\"echo a\\\"\"\nstep_a_tier = \"commit\"\n"
                    .to_owned(),
                "step a: quotes are not supported in step_a_command; put the command in a script",
            ),
            (
                format!("extra_steps = \"a\"\n{ok}step_a_version = \" \"\n"),
                "key `step_a_version` has an empty value",
            ),
            (
                format!("extra_steps = \"a\"\n{ok}step_a_baseline = \"a.txt b.txt\"\n"),
                "key `step_a_baseline` takes one file path",
            ),
            (
                format!("extra_steps = \"a\"\n{ok}step_a_baseline = \"tools/\"\n"),
                "key `step_a_baseline` takes one file path",
            ),
            (
                format!("extra_steps = \"a\"\n{ok}step_a_baseline = \"../a.txt\"\n"),
                "key `step_a_baseline` takes a path inside the repository",
            ),
            (
                format!(
                    "extra_steps = \"a\"\n{ok}step_a_baseline = \"a.txt\"\nstep_a_adapter = \"json\"\n"
                ),
                "key `step_a_adapter` takes `cargo-metadata` or `cargo-dupes` or `rustqual-cycles` or `find-dup-defs`, not `json`",
            ),
            (
                format!("extra_steps = \"a\"\n{ok}step_a_adapter = \"cargo-metadata\"\n"),
                "key `step_a_adapter` needs `step_a_baseline`",
            ),
            (
                format!("extra_steps = \"a\"\n{ok}step_a_baseline = \"./a.txt\"\n"),
                "key `step_a_baseline` takes a path from the repository root",
            ),
        ] {
            let problem = parse(&text).expect_err(&text);
            assert!(problem.contains(expected), "{text}: {problem}");
        }
    }

    #[test]
    fn a_name_may_end_in_a_suffix_word() {
        let config = parse(concat!(
            "extra_steps = \"x_tier\"\n",
            "step_x_tier_command = \"true\"\n",
            "step_x_tier_tier = \"land\"\n",
        ))
        .expect("имя с суффиксом");
        assert_eq!(config.extra_steps[0].name, "x_tier");
    }

    #[test]
    fn tiers_select_steps_by_run() {
        use super::{ExtraStep, StepTier};
        let step = |tier| ExtraStep {
            name: "s".to_owned(),
            command: vec!["true".to_owned()],
            tier,
            timeout: None,
            version: None,
            baseline: None,
            adapter: None,
        };
        // (ярус шага, commit-прогон, land-прогон, nightly-прогон)
        for (tier, commit, land, nightly) in [
            (StepTier::Commit, true, true, false),
            (StepTier::Land, false, true, false),
            (StepTier::Nightly, false, false, true),
        ] {
            let step = step(tier);
            assert_eq!(step.runs(false, false), commit, "{tier:?} commit");
            assert_eq!(step.runs(true, false), land, "{tier:?} land");
            assert_eq!(step.runs(false, true), nightly, "{tier:?} nightly");
        }
    }
}
