//! Настройка инструмента под продукт — файл `dacc.toml` в корне
//! репозитория (решение 20).
//!
//! Формат — то же плоское подмножество TOML, что у событий журнала: разбор
//! берётся из `dacc_journal::format`, своего парсера и новых зависимостей
//! нет (решения 14 и 15). Отсутствие файла означает соглашения DACC:
//! умолчания повторяют прежнюю зашитую раскладку.
//!
//! Настройке подлежит форма, а не правило: корень реестра, набор типов темы и
//! её предел, ссылка на правила коммитов продукта, темы служебных коммитов
//! журнала и пол числа прошедших атакующих doctest. Трейлер основания,
//! неизменность события, доказательство, формат журнала и машинный контракт
//! вывода не настраиваются.
//!
//! Добавочные шаги калитки — семейство ключей `extra_steps` и `step_<имя>_*`
//! (`config::extra`).
//!
//! Значение-команда — `gate_command` и `message_command` — делегирует проверку
//! проекту: DACC запускает её и считает её вердикт своим. `regen_command`
//! делегирует проекту перепорождение его собственных порождённых файлов.
//!
//! `tests_floor` (работа w-gate-tests-floor, с 1.2.0) — нижняя граница числа прошедших тестов:
//! без ключа проверки нет.
//!
//! `harness_false_targets` (работа w-nextest-harness-silent, с 1.2.0) называет цели
//! `harness = false`, которым владелец дерева разрешил шаг тестов; без ключа такая цель отказывает.
//!
//! `sweep_keep_days` (работа w-build-dir-sweep, ADR-2026-086, с 1.2.0) — окно хранения чистки каталогов
//! сборки в днях: без ключа чистка выключена, журнал использования пишется всегда. Ключ не ручка
//! ослабления: на вердикт калитки он не влияет.
//!
//! `commit_test_profile` (ADR-2026-084) называет профиль nextest яруса коммита:
//! калитка коммита гоняет тесты этого профиля, посадка и `gate --full` — все.
//! Без ключа ярус коммита гоняет все тесты, как в 1.1.
//!
//! `quality_files` и `quality_baselines` (ADR-2026-082, работа w-rules-protection) называют файлы
//! правил качества проекта сверх встроенных и файлы баз принятых нарушений: правка первых —
//! ручка ослабления, правка вторых — ручка, если добавлена строка.
//!
//! Настройка читается из того же дерева, что и проверяемое: калитка — из
//! проверяемого дерева, проверка сообщения — из индекса или из дерева коммита,
//! команды журнала — из рабочего дерева. Иначе правка настройки в рабочей копии
//! меняла бы вердикт для чужого дерева.
//!
//! Разбор строгий, как у журнала: неизвестный ключ, пустое значение,
//! нечисловой предел, тип не в верхнем регистре и неизвестная подстановка —
//! отказ с именем ключа. Негодная настройка — ошибка запуска команды, а не
//! отказ проверки: инструмент не работает по испорченной настройке.

pub(crate) mod extra;
mod values;

use crate::{gitcmd, layout};
use dacc_journal::format;
pub use extra::ExtraStep;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
pub(crate) use values::TARGET_KINDS;
use values::{
    command, commit_ref, debt_capacity, directory, paths, profile_name, protected_paths,
    sweep_keep_days, target_names, template, tests_floor, types,
};

/// Настройка продукта; умолчания — соглашения DACC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Корень реестра: из него выводятся таксономия, работы, срезы, журнал и
    /// манифест крейта документов.
    pub doc: String,
    /// Плоский файл идентификаторов долга продукта (решение 62), путь от корня
    /// репозитория; `None` — своего реестра долга у продукта нет. Файл читает
    /// скан реестра, а не инструмент.
    pub debt_ids: Option<String>,
    /// Типы темы — закрытый набор.
    pub commit_types: Vec<String>,
    /// Предел длины темы в знаках.
    pub subject_limit: usize,
    /// Правила коммитов продукта — то, что названо в скобках в тексте отказа.
    pub commit_rules: String,
    /// Тема коммита события «работа начата».
    pub subject_started: String,
    /// Тема коммита события «работа приземлена».
    pub subject_landed: String,
    /// Тема коммита события «работа брошена».
    pub subject_abandoned: String,
    /// Тема коммита события «срез закрыт».
    pub subject_slice_closed: String,
    /// Тема коммита восстановления журнала из истории.
    pub subject_imported: String,
    /// Тема коммита ремонта журнала отменой событий.
    pub subject_voided: String,
    /// Пол числа прошедших атакующих doctest: ниже него калитка отказывает; при
    /// явно заданном ключе отказывает и выше (`doctest_floor_exact`).
    pub doctest_floor: usize,
    /// Пол задан в настройке явно: тогда он точный — прошедших атак ровно
    /// столько, сколько записано. Не задан — нижняя граница по умолчанию.
    pub doctest_floor_exact: bool,
    /// Нижняя граница числа прошедших тестов полного прогона (работа w-gate-tests-floor, с 1.2.0):
    /// калитка сверяет с ней число из итога nextest на посадке, `gate --full` и дереве без
    /// `commit_test_profile`; ярус с профилем, ярус записей и проект с `gate_command` пол не
    /// сверяют, и вердикт это называет. `None` — проверки нет, как в 1.1.
    pub tests_floor: Option<usize>,
    /// Цели `harness = false`, которым владелец дерева разрешил шаг тестов (работа
    /// w-nextest-harness-silent, с 1.2.0): имя цели или `член/цель`. Цель с `harness = false` в
    /// манифесте члена, не названная здесь, отказывает шаг тестов калитки: nextest читает молчащую на
    /// `--list` цель как бинарь без тестов и не запускает её. Пусто — любая такая цель отказывает.
    /// Имя без такой цели тоже отказывает. Добавление имени — ручка ослабления.
    pub harness_false_targets: Vec<String>,
    /// Окно хранения чистки каталогов сборки в днях (работа w-build-dir-sweep, ADR-2026-086, с
    /// 1.2.0): записи сборки, не использованные дольше окна, чистка удаляет. `None` — чистка
    /// выключена, как в 1.1; журнал использования пишется и тогда. Ключ вердикт не меняет.
    pub sweep_keep_days: Option<u64>,
    /// Проверочная ёмкость (ADR-54): сколько работ может быть взято в работу
    /// одновременно; равна лимиту незавершённой работы напрямую.
    pub verification_capacity: usize,
    /// Ключ `verification_capacity` задан явно: уровень L4 требует ёмкость,
    /// названную проектом, а не умолчание.
    pub verification_capacity_set: bool,
    /// Ослабляющий храповик коммит приземляется только подписанным
    /// (`git verify-commit`), даже при праве loosen (ADR-2026-061).
    pub loosen_requires_signature: bool,
    /// Коммит, по который выдачи прав профилям считаются одобренными без
    /// приземления (граница старой истории, ADR-2026-061); `None` — границы нет.
    /// Значение — ревизия, а не разрешённый хэш: разрешает её проверка прав.
    pub admission_approved_through: Option<String>,
    /// Коммит, по который приземления в журнале не судятся по привязке ревью к
    /// дереву при пересмотре (граница старой истории, ADR-2026-080); `None` —
    /// границы нет. Значение — ревизия: в силе она только приземлённая
    /// держателем loosen (`gate::journal_through`).
    pub review_binding_through: Option<String>,
    /// Ёмкость долга (ADR-2026-065): сколько записей `known` во всех `rule!`
    /// допустимо; `None` — предела нет, проверки нет.
    pub debt_capacity: Option<usize>,
    /// Команда проекта, выполняемая шагом калитки; `None` — шага нет.
    pub gate_command: Option<Vec<String>>,
    /// Команда проекта, проверяющая форму темы; `None` — форму проверяет сам
    /// DACC.
    pub message_command: Option<Vec<String>>,
    /// Команда проекта, перепорождающая его собственные порождённые файлы
    /// (сайт, схемы): её запускает коммит перед набором путей, а изменённые ею
    /// файлы входят в коммит; `None` — проект своих порождённых файлов не имеет.
    pub regen_command: Option<Vec<String>>,
    /// Порождённые файлы проекта — пути (файл или каталог) от корня репозитория,
    /// которые перепорождает `regen_command`. Различие в них не обесценивает
    /// проверку `review!`, привязанную к дереву (ADR-2026-066); читается из
    /// дерева родителя приземляемого коммита, как и записи проверок. Пусто —
    /// проект порождённых файлов, которые приземление должно прощать, не объявил
    /// (директивы `AGENTS.md`, снимок рабочего пространства и проекции правил
    /// DACC прощает всегда).
    pub derived_paths: Vec<String>,
    /// Добавочные шаги калитки по ярусам commit, land и nightly (ADR-2026-082);
    /// ключи `extra_steps` и `step_<имя>_*`. Пусто — шагов нет.
    pub extra_steps: Vec<ExtraStep>,
    /// Профиль nextest яруса коммита (ADR-2026-084): калитка коммита гоняет тесты
    /// этого профиля, посадка и `gate --full` — все тесты. `None` — все тесты
    /// и на ярусе коммита, как в 1.1.
    pub commit_test_profile: Option<String>,
    /// Файлы правил качества проекта сверх встроенных (ADR-2026-082, 84, работа
    /// w-rules-protection): элемент без `/` — имя файла в любом каталоге, с `/` — путь от
    /// корня репозитория. Любая правка такого файла — ручка ослабления; ключ дополняет
    /// умолчание (`loosening::quality`), и сужение списка — тоже ручка.
    pub quality_files: Vec<String>,
    /// Файлы баз принятых нарушений (путь, как у `quality_files`): правка, где одни
    /// удаления строк, свободна, добавленная строка — ручка ослабления.
    pub quality_baselines: Vec<String>,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            doc: "doc".to_owned(),
            debt_ids: None,
            commit_types: [
                "FEAT", "FIX", "REFACTOR", "TEST", "DOCS", "ADR", "PLAN", "CHORE",
            ]
            .iter()
            .map(|kind| (*kind).to_owned())
            .collect(),
            subject_limit: 72,
            commit_rules: "commit rules".to_owned(),
            subject_started: "[PLAN]({scope}): work {id} started".to_owned(),
            subject_landed: "[PLAN]({scope}): work {id} landed".to_owned(),
            subject_abandoned: "[PLAN]({scope}): work {id} abandoned".to_owned(),
            subject_slice_closed: "[PLAN]({scope}): slice {id} closed".to_owned(),
            subject_imported: "[PLAN]({scope}): journal restored from history".to_owned(),
            subject_voided: "[PLAN]({scope}): journal repaired by void".to_owned(),
            doctest_floor: 20,
            doctest_floor_exact: false,
            tests_floor: None,
            harness_false_targets: Vec::new(),
            sweep_keep_days: None,
            verification_capacity: 1,
            verification_capacity_set: false,
            loosen_requires_signature: false,
            admission_approved_through: None,
            review_binding_through: None,
            debt_capacity: None,
            gate_command: None,
            message_command: None,
            regen_command: None,
            derived_paths: Vec::new(),
            extra_steps: Vec::new(),
            commit_test_profile: None,
            quality_files: Vec::new(),
            quality_baselines: Vec::new(),
        }
    }
}

impl Config {
    /// Таксономия реестра: значения оси подсистем — области темы коммита.
    pub fn taxonomy(&self) -> String {
        format!("{}/taxonomy.rs", self.doc)
    }

    /// Каталог единиц работы: основание коммита обязано лежать здесь.
    pub fn work_dir(&self) -> String {
        format!("{}/work", self.doc)
    }

    /// Каталог срезов: основание коммита закрытия среза (решение 15).
    pub fn slice_dir(&self) -> String {
        format!("{}/slice", self.doc)
    }

    /// Каталог журнала работы (решение 15): прежние файлы событий, замороженная
    /// история.
    pub fn journal_dir(&self) -> String {
        format!("{}/journal", self.doc)
    }

    /// Каталог инструкций повышения версии (решение 44).
    pub fn upgrade_dir(&self) -> String {
        format!("{}/upgrade", self.doc)
    }

    /// Одна запись журнала работы (решение 43): `doc/journal.toml`, куда
    /// дописываются новые события.
    pub fn journal_file(&self) -> String {
        format!("{}/journal.toml", self.doc)
    }

    /// Манифест крейта документов: его сборка сворачивает журнал.
    pub fn doc_manifest(&self) -> String {
        format!("{}/Cargo.toml", self.doc)
    }

    /// Настройка из каталога дерева — рабочего или выгруженного. Нет файла —
    /// умолчания.
    pub fn read_dir(dir: &Path) -> Result<Config, String> {
        match fs::read_to_string(dir.join(layout::CONFIG)) {
            Ok(text) => Config::parse(&text).map_err(|problem| named(&problem)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Config::default()),
            Err(error) => Err(format!("{} is not readable: {error}", layout::CONFIG)),
        }
    }

    /// Настройка из дерева git репозитория в `dir`: пустая строка — индекс,
    /// иначе ревизия. Нет файла в дереве — умолчания.
    pub fn read_tree(dir: &Path, tree: &str) -> Result<Config, String> {
        let spec = format!("{tree}:{}", layout::CONFIG);
        match gitcmd::read(dir, &["show", &spec]) {
            Some(text) => Config::parse(&text).map_err(|problem| named(&problem)),
            None => Ok(Config::default()),
        }
    }

    /// Разбор текста настройки; ошибка называет ключ.
    fn parse(text: &str) -> Result<Config, String> {
        let record = format::parse(text).map_err(|error| {
            format!(
                "line {}: the flat TOML subset takes blank lines, `# comment` and `key = \"value\"`",
                error.line
            )
        })?;
        let mut config = Config::default();
        // Шаги — семейство ключей: собираются после разбора всех ключей.
        let mut step_list: Option<&str> = None;
        let mut step_keys: Vec<(String, String)> = Vec::new();
        for (key, value) in &record.fields {
            let value = value.trim();
            if value.is_empty() {
                return Err(format!("key `{key}` has an empty value"));
            }
            match key.as_str() {
                "doc" => config.doc = directory(key, value, "doc")?,
                "debt_ids" => config.debt_ids = Some(directory(key, value, "debt.ids")?),
                "commit_types" => config.commit_types = types(key, value)?,
                "subject_limit" => {
                    config.subject_limit = value.parse().map_err(|_| {
                        format!("key `{key}` takes a number of characters, not `{value}`; a valid entry is `72`")
                    })?;
                }
                "commit_rules" => value.clone_into(&mut config.commit_rules),
                "subject_started" => config.subject_started = template(key, value)?,
                "subject_landed" => config.subject_landed = template(key, value)?,
                "subject_abandoned" => config.subject_abandoned = template(key, value)?,
                "subject_slice_closed" => config.subject_slice_closed = template(key, value)?,
                "subject_imported" => config.subject_imported = template(key, value)?,
                "subject_voided" => config.subject_voided = template(key, value)?,
                "doctest_floor" => {
                    config.doctest_floor = value.parse().map_err(|_| {
                        format!("key `{key}` takes a number of passed doctests, not `{value}`; a valid entry is `20`")
                    })?;
                    config.doctest_floor_exact = true;
                }
                "tests_floor" => config.tests_floor = Some(tests_floor(key, value)?),
                "harness_false_targets" => {
                    config.harness_false_targets = target_names(key, value)?;
                }
                "sweep_keep_days" => config.sweep_keep_days = Some(sweep_keep_days(key, value)?),
                "verification_capacity" => {
                    config.verification_capacity = value.parse().map_err(|_| {
                        format!("key `{key}` takes a number of works in flight, not `{value}`; a valid entry is `1`")
                    })?;
                    config.verification_capacity_set = true;
                    if config.verification_capacity == 0 {
                        return Err(format!(
                            "key `{key}` takes a number above zero, not `{value}`; a valid entry is `1`"
                        ));
                    }
                }
                "loosen_requires_signature" => {
                    config.loosen_requires_signature = value.parse().map_err(|_| {
                        format!("key `{key}` takes `true` or `false`, not `{value}`; a valid entry is `true`")
                    })?;
                }
                "admission_approved_through" => {
                    config.admission_approved_through = Some(commit_ref(key, value)?);
                }
                "review_binding_through" => {
                    config.review_binding_through = Some(commit_ref(key, value)?);
                }
                "debt_capacity" => config.debt_capacity = Some(debt_capacity(key, value)?),
                "gate_command" => config.gate_command = Some(command(key, value)?),
                "message_command" => config.message_command = Some(command(key, value)?),
                "regen_command" => config.regen_command = Some(command(key, value)?),
                "derived_paths" => config.derived_paths = paths(key, value, "site/src")?,
                "commit_test_profile" => {
                    config.commit_test_profile = Some(profile_name(key, value)?);
                }
                "quality_files" => {
                    config.quality_files = protected_paths(key, value, "tools/nightly/coverage")?;
                }
                "quality_baselines" => {
                    config.quality_baselines =
                        protected_paths(key, value, "tools/lint-baseline.txt")?;
                }
                "extra_steps" => step_list = Some(value),
                _ if key.starts_with("step_") => step_keys.push((key.clone(), value.to_owned())),
                // Переименованный ключ отказывается явно, без псевдонима: проект
                // переносит настройку осознанно (см. `upgrade!` u-1-0-0).
                "wip_limit" => {
                    return Err(
                        "key `wip_limit` was renamed to `verification_capacity` (1.0.0)".to_owned(),
                    );
                }
                _ => return Err(format!("unknown key `{key}`")),
            }
        }
        config.extra_steps = extra::assemble(step_list, &step_keys)?;
        Ok(config)
    }
}

/// Тема служебного коммита из шаблона: подстановки `{scope}` и `{id}`.
pub fn fill(template: &str, scope: &str, id: &str) -> String {
    template.replace("{scope}", scope).replace("{id}", id)
}

/// Имя файла настройки в тексте ошибки: ошибка называет файл, а не только ключ.
fn named(problem: &str) -> String {
    format!("{}: {problem}", layout::CONFIG)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_the_conventions_of_dacc() {
        let config = Config::default();
        assert_eq!(config.taxonomy(), "doc/taxonomy.rs");
        assert_eq!(config.work_dir(), "doc/work");
        assert_eq!(config.slice_dir(), "doc/slice");
        assert_eq!(config.journal_dir(), "doc/journal");
        assert_eq!(config.doc_manifest(), "doc/Cargo.toml");
        assert_eq!(config.subject_limit, 72);
        assert_eq!(config.commit_rules, "commit rules");
        assert_eq!(config.doctest_floor, 20);
        assert!(!config.doctest_floor_exact, "умолчание — не точный пол");
        assert_eq!(config.gate_command, None);
        assert_eq!(config.message_command, None);
        assert!(config.commit_types.contains(&"CHORE".to_owned()));
        assert_eq!(
            fill(&config.subject_started, "cli", "w0033"),
            "[PLAN](cli): work w0033 started"
        );
        assert_eq!(
            fill(&config.subject_imported, "cli", "w0033"),
            "[PLAN](cli): journal restored from history"
        );
    }

    #[test]
    fn values_replace_the_conventions() {
        let config = Config::parse(concat!(
            "# раскладка продукта\n",
            "doc = \"docs/registry/\"\n",
            "debt_ids = \"tools/debt.ids\"\n",
            "commit_types = \"FEAT CHANGE\"\n",
            "subject_limit = \"90\"\n",
            "commit_rules = \"docs/COMMITS.md\"\n",
            "subject_started = \"[CHANGE]({scope}): started {id}\"\n",
            "doctest_floor = \"5\"\n",
            "verification_capacity = \"3\"\n",
            "loosen_requires_signature = \"true\"\n",
            "gate_command = \"make  check --all\"\n",
            "message_command = \"scripts/commit-msg\"\n",
            "regen_command = \"cargo run -q --bin export\"\n",
            "derived_paths = \"site/src/ docs/schema.json\"\n",
        ))
        .expect("настройка разобрана");
        assert_eq!(config.doctest_floor, 5);
        assert_eq!(config.debt_ids.as_deref(), Some("tools/debt.ids"));
        assert!(config.doctest_floor_exact, "заданный пол — точный");
        assert_eq!(config.verification_capacity, 3);
        assert!(config.loosen_requires_signature);
        assert!(!Config::default().loosen_requires_signature);
        // Команда разбивается по пробелам: первое слово — программа, остальные —
        // аргументы; оболочки нет.
        assert_eq!(
            config.gate_command.as_deref(),
            Some(["make".to_owned(), "check".to_owned(), "--all".to_owned()].as_slice())
        );
        assert_eq!(
            config.message_command.as_deref(),
            Some(["scripts/commit-msg".to_owned()].as_slice())
        );
        assert_eq!(
            config.regen_command.as_deref(),
            Some(
                ["cargo", "run", "-q", "--bin", "export"]
                    .map(str::to_owned)
                    .as_slice()
            )
        );
        assert_eq!(config.derived_paths, ["site/src", "docs/schema.json"]);
        assert!(Config::default().derived_paths.is_empty());
        assert_eq!(config.work_dir(), "docs/registry/work");
        assert_eq!(config.journal_dir(), "docs/registry/journal");
        assert_eq!(config.commit_types, ["FEAT", "CHANGE"]);
        assert_eq!(config.subject_limit, 90);
        assert_eq!(config.commit_rules, "docs/COMMITS.md");
        assert_eq!(
            fill(&config.subject_started, "cli", "w0001"),
            "[CHANGE](cli): started w0001"
        );
        // Ключи, которых нет в файле, остаются умолчаниями.
        assert_eq!(config.subject_landed, Config::default().subject_landed);
    }

    #[test]
    fn each_refusal_names_its_key() {
        for (text, expected) in [
            ("docs = \"x\"\n", "unknown key `docs`"),
            (
                "subject_limit = \"много\"\n",
                "key `subject_limit` takes a number",
            ),
            (
                "commit_types = \"\"\n",
                "key `commit_types` has an empty value",
            ),
            (
                "commit_types = \"feat\"\n",
                "type `feat` is not in uppercase",
            ),
            ("doc = \"/\"\n", "key `doc` has an empty value"),
            (
                "debt_ids = \"../debt.ids\"\n",
                "key `debt_ids` takes a path inside the repository",
            ),
            (
                "debt_ids = \"/etc/debt.ids\"\n",
                "key `debt_ids` takes a path inside the repository",
            ),
            ("debt_ids = \"\"\n", "key `debt_ids` has an empty value"),
            (
                "doctest_floor = \"половина\"\n",
                "key `doctest_floor` takes a number of passed doctests",
            ),
            (
                "loosen_requires_signature = \"yes\"\n",
                "key `loosen_requires_signature` takes `true` or `false`",
            ),
            (
                "gate_command = \"  \"\n",
                "key `gate_command` has an empty value",
            ),
            (
                "message_command = \"\"\n",
                "key `message_command` has an empty value",
            ),
            (
                "regen_command = \" \"\n",
                "key `regen_command` has an empty value",
            ),
            (
                "derived_paths = \"site/src ../outside\"\n",
                "key `derived_paths` takes a path inside the repository",
            ),
            (
                "derived_paths = \" \"\n",
                "key `derived_paths` has an empty value",
            ),
            (
                "subject_landed = \"[PLAN]({scope}): {work} landed\"\n",
                "unknown substitution `{work}`",
            ),
            (
                "subject_landed = \"[PLAN]({scope): landed\"\n",
                "`{` without `}`",
            ),
            ("[table]\n", "line 1: the flat TOML subset"),
            (
                "verification_capacity = \"много\"\n",
                "key `verification_capacity` takes a number of works in flight",
            ),
            (
                "verification_capacity = \"0\"\n",
                "key `verification_capacity` takes a number above zero",
            ),
        ] {
            let problem = Config::parse(text).expect_err(text);
            assert!(problem.contains(expected), "{text}: {problem}");
        }
    }

    /// Отказ по числовому ключу показывает годную запись в кавычках — что
    /// писать вместо неверного значения, а не только сам ключ.
    #[test]
    fn numeric_refusal_shows_a_valid_entry() {
        for (text, valid) in [
            ("subject_limit = \"много\"\n", "a valid entry is `72`"),
            ("doctest_floor = \"половина\"\n", "a valid entry is `20`"),
            (
                "verification_capacity = \"много\"\n",
                "a valid entry is `1`",
            ),
        ] {
            let problem = Config::parse(text).expect_err(text);
            assert!(problem.contains(valid), "{text}: {problem}");
        }
    }

    /// Граница одобренных выдач прав — шестнадцатеричная ссылка на коммит.
    #[test]
    fn the_approval_boundary_is_a_hexadecimal_commit() {
        let config = Config::parse("admission_approved_through = \"f5b4196\"\n").expect("ключ");
        assert_eq!(
            config.admission_approved_through.as_deref(),
            Some("f5b4196")
        );
        assert_eq!(Config::default().admission_approved_through, None);
        for text in ["zzzz", "abc", "main"] {
            let problem = Config::parse(&format!("admission_approved_through = \"{text}\"\n"))
                .expect_err(text);
            assert!(problem.contains("takes a commit hash"), "{text}: {problem}");
        }
    }

    /// Граница привязки ревью — тоже шестнадцатеричная ссылка на коммит.
    #[test]
    fn the_review_binding_boundary_is_a_hexadecimal_commit() {
        let config = Config::parse("review_binding_through = \"0de7e0b\"\n").expect("ключ");
        assert_eq!(config.review_binding_through.as_deref(), Some("0de7e0b"));
        assert_eq!(config.admission_approved_through, None);
        assert_eq!(Config::default().review_binding_through, None);
        for text in ["zzzz", "abc", "main"] {
            let problem =
                Config::parse(&format!("review_binding_through = \"{text}\"\n")).expect_err(text);
            assert!(problem.contains("takes a commit hash"), "{text}: {problem}");
        }
    }

    /// Ёмкость долга — неотрицательное число; нет ключа — предела нет.
    #[test]
    fn the_debt_capacity_is_a_count() {
        let capacity = |text: &str| Config::parse(&format!("debt_capacity = \"{text}\"\n"));
        assert_eq!(capacity("20").expect("число").debt_capacity, Some(20));
        assert_eq!(capacity("0").expect("нуль").debt_capacity, Some(0));
        assert_eq!(Config::default().debt_capacity, None);
        for text in ["много", "-1", "2.5"] {
            let problem = capacity(text).expect_err(text);
            assert!(
                problem.contains("key `debt_capacity` takes a number"),
                "{text}: {problem}"
            );
        }
    }

    /// Профиль яруса коммита — имя профиля nextest; нет ключа — все тесты.
    #[test]
    fn the_commit_test_profile_is_a_nextest_profile_name() {
        let profile = |text: &str| Config::parse(&format!("commit_test_profile = \"{text}\"\n"));
        for text in ["fast", "Fast_2", "a-b"] {
            let config = profile(text).expect(text);
            assert_eq!(config.commit_test_profile.as_deref(), Some(text));
        }
        assert_eq!(Config::default().commit_test_profile, None);
        for text in [
            "",
            "  ",
            "a b",
            "fast;rm",
            "--x y",
            "бысрый",
            "a/b",
            "a.b",
            "-x",
        ] {
            let problem = profile(text).expect_err(text);
            assert!(
                problem.contains("key `commit_test_profile`"),
                "{text}: {problem}"
            );
        }
    }

    /// Пол числа тестов — неотрицательное число; нет ключа — проверки нет; нечисловое — отказ с ключом.
    #[test]
    fn the_tests_floor_is_a_number_and_absent_means_no_check() {
        let floor = |text: &str| Config::parse(&format!("tests_floor = \"{text}\"\n"));
        for (text, number) in [("1200", 1200), ("0", 0)] {
            assert_eq!(floor(text).expect(text).tests_floor, Some(number));
        }
        assert_eq!(Config::default().tests_floor, None);
        for text in ["много", "-1", "1.5", "12 3"] {
            let problem = floor(text).expect_err(text);
            assert!(
                problem.contains("key `tests_floor` takes a number of passed tests"),
                "{text}: {problem}"
            );
            assert!(problem.contains("a valid entry is `1200`"), "{problem}");
        }
        let empty = floor("").expect_err("пустое значение");
        assert!(
            empty.contains("key `tests_floor` has an empty value"),
            "{empty}"
        );
    }

    /// Цели `harness = false` — имена через пробел, `цель`, `член/цель` или `член/вид/цель`; нет ключа — список пуст.
    #[test]
    fn the_harness_false_targets_are_names_of_targets() {
        let names = |text: &str| Config::parse(&format!("harness_false_targets = \"{text}\"\n"));
        assert_eq!(
            names("engine-wal db/bench.x db/test/t.x")
                .expect("имена")
                .harness_false_targets,
            ["engine-wal", "db/bench.x", "db/test/t.x"]
        );
        assert!(Config::default().harness_false_targets.is_empty());
        for text in [
            "a/x/t",
            "a/lib/",
            "a//t",
            "a/test/",
            "/test/t",
            "a/test/t/u",
            "/a",
            "a/",
            "a b/",
            "a$",
        ] {
            let problem = names(text).expect_err(text);
            assert!(
                problem.contains("key `harness_false_targets` takes target names"),
                "{text}: {problem}"
            );
            assert!(
                problem.contains("a valid entry is `engine-wal`"),
                "{problem}"
            );
        }
        let empty = names("").expect_err("пустое значение");
        assert!(
            empty.contains("key `harness_false_targets` has an empty value"),
            "{empty}"
        );
    }

    /// Окно чистки — число дней не меньше одного; нет ключа — чистка выключена; нуль и нечисло — отказ с ключом.
    #[test]
    fn the_sweep_keep_days_is_a_positive_number_and_absent_means_off() {
        let days = |text: &str| {
            Config::parse(&format!("sweep_keep_days = \"{text}\"\n")).map(|c| c.sweep_keep_days)
        };
        assert_eq!(days("3"), Ok(Some(3)));
        assert_eq!(days("365"), Ok(Some(365)));
        assert_eq!(Config::default().sweep_keep_days, None);
        let refusals: Vec<String> = ["0", "много", "-1", "1.5", "2 3"]
            .iter()
            .filter_map(|text| days(text).err())
            .collect();
        assert_eq!(refusals.len(), 5, "{refusals:?}");
        assert!(refusals.iter().all(|problem| {
            problem.contains("key `sweep_keep_days` takes a number of days above zero")
                && problem.contains("a valid entry is `3`")
        }));
        let empty = days("").unwrap_err();
        assert!(
            empty.contains("key `sweep_keep_days` has an empty value"),
            "{empty}"
        );
    }

    /// Файлы правил качества и базы — списки путей; ключ дополняет умолчание, а не заменяет.
    #[test]
    fn the_quality_keys_are_lists_of_paths() {
        let config = Config::parse(
            "quality_files = \".config/nextest.toml tools/nightly/ strict.toml\"\nquality_baselines = \"tools/base.txt\"\n",
        )
        .expect("ключи разобраны");
        assert_eq!(
            config.quality_files,
            [".config/nextest.toml", "tools/nightly/", "strict.toml"]
        );
        assert_eq!(config.quality_baselines, ["tools/base.txt"]);
        // Хвостовой `/` — признак каталога: остаётся ровно одним, `ci` без него — другой элемент.
        let slashes = Config::parse("quality_files = \"ci/ ci b//\"\n").expect("ключ разобран");
        assert_eq!(slashes.quality_files, ["ci/", "ci", "b/"]);
        assert!(Config::default().quality_files.is_empty());
        assert!(Config::default().quality_baselines.is_empty());
        for key in ["quality_files", "quality_baselines"] {
            for text in [
                "", "  ", "a ../b", "/abs", "./a", "a/../b", "a/./b", "a//b", ".", "/",
            ] {
                let problem = Config::parse(&format!("{key} = \"{text}\"\n")).expect_err(text);
                assert!(
                    problem.contains(&format!("key `{key}`")),
                    "{text}: {problem}"
                );
            }
            // Отказ называет сам элемент, не весь список.
            for (list, element) in [("ok ./a", "./a"), ("ok a/../b", "a/../b"), ("ok /a", "/a")] {
                let problem = Config::parse(&format!("{key} = \"{list}\"\n")).expect_err(list);
                assert!(
                    problem.contains(&format!("`{element}`")),
                    "{list}: {problem}"
                );
            }
        }
    }

    #[test]
    fn a_missing_file_means_the_conventions() {
        // Каталог исходников инструмента: настройки в нём нет и быть не может.
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        assert_eq!(
            Config::read_dir(&dir).expect("нет файла"),
            Config::default()
        );
    }
}
