//! Чистка каталогов сборки по журналу использования (ADR-2026-086, работа w-build-dir-sweep).
//! Каталоги сборки растут без предела, а срок использования файла по atime не узнать (noatime,
//! relatime). dacc знает сам, что использовано: по JSON cargo в сборках, которые запускает он
//! (шаги калитки и `cargo dacc run`), он ведёт журнал `<каталог сборки>/dacc-sweep/used.tsv`
//! ([`used`]), а чистка удаляет записи профилей, чей хэш не использован за окно `sweep_keep_days`
//! ([`clean`]), под защитой пути ([`guard`]) и именами строго известной формы ([`form`]).
//!
//! Журнал пишется всегда; чистка включена ключом `sweep_keep_days` в `dacc.toml`, не чаще раза в час
//! на каталог (отметка `dacc-sweep/swept`), и по команде `cargo dacc sweep [--dry-run]`. Сбой чистки
//! не меняет ни вердикт, ни код выхода: он даёт строку на stderr, и только. Прогон dacc, что собирает
//! в каталоге, держит общий замок `dacc-sweep/use.lock` ([`inuse`]) с запуска cargo до записи журнала;
//! чистка берёт его исключительно без ожидания и занятый каталог пропускает (from 1.2.0).
//!
//! Границы названы ограничением `l-build-dir-sweep-scope`: каталоги, сборки в которых dacc не видит в JSON
//! (атаки, проба, cov, mutants, tool, tmp), и каталоги тестовой машины не чистятся; «использовано» —
//! только сборки dacc.

mod clean;
mod form;
mod guard;
mod inuse;
mod linked;
#[cfg(test)]
mod tests;
mod used;

use crate::config::Config;
use crate::format;
use crate::git;
use crate::outcome;
use clean::{clean_profile, Judge};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) use clean::Profile;
pub(crate) use inuse::{hold as hold_build, Building};

/// Секунд в сутках.
const DAY: u64 = 86_400;

/// Не чаще раза в час на каталог сборки.
const HOUR: u64 = 3_600;

/// Срок хранения записей журнала, пока ключа нет: журнал пишется и без чистки, чтобы включение не
/// начинало с пустого, но растет он не бесконечно.
const UNKEYED_DAYS: u64 = 60;

/// Файл отметки последней чистки в каталоге журнала.
const MARK: &str = "swept";

/// Дерево, чьи сборки чистятся: корень (его чистка не тронет) и окно из `dacc.toml`.
pub(crate) struct Tree {
    pub(crate) root: PathBuf,
    /// Окно хранения в днях; `None` — чистка выключена.
    pub(crate) keep_days: Option<u64>,
}

impl Tree {
    /// Дерево каталога `dir`: корень репозитория и настройка из него; вне репозитория — сам `dir`
    /// и его `dacc.toml`. Негодная настройка не отказ: чистка выключена.
    pub(crate) fn open(dir: &Path) -> Tree {
        if let Ok(repo) = git::Repo::discover(dir) {
            return Tree {
                root: repo.root,
                keep_days: repo.config.sweep_keep_days,
            };
        }
        Tree {
            root: dir.to_owned(),
            keep_days: Config::read_dir(dir)
                .ok()
                .and_then(|config| config.sweep_keep_days),
        }
    }
}

/// Условия одной чистки.
pub(crate) struct SweepPlan<'a> {
    pub(crate) window_days: u64,
    /// «Сейчас» в секундах Unix.
    pub(crate) now: u64,
    /// Только перечислить, ничего не удаляя.
    pub(crate) dry_run: bool,
    /// Корень репозитория: объемлющий его каталог сборки не чистится.
    pub(crate) root: &'a Path,
    /// Домашний каталог: объемлющий его каталог сборки не чистится.
    pub(crate) home: Option<&'a Path>,
}

/// Что сделала чистка одного каталога сборки.
pub(crate) struct SweepReport {
    pub(crate) dir: PathBuf,
    pub(crate) dry_run: bool,
    /// Причина отказа чистить каталог (защита пути); тогда профилей нет.
    pub(crate) refused: Option<String>,
    /// Причина, по которой допущенный каталог пропущен целиком: в нём собирает другой прогон dacc.
    pub(crate) skipped: Option<String>,
    pub(crate) profiles: Vec<Profile>,
    /// Удалено записей и их размер во всех профилях.
    pub(crate) removed: usize,
    pub(crate) bytes: u64,
}

/// Текущее время в секундах Unix.
pub(crate) fn now() -> u64 {
    u64::try_from(crate::platform::now_ms() / 1000).unwrap_or(u64::MAX)
}

/// Чистит каталог сборки `dir` по его журналу.
pub(crate) fn sweep_dir(dir: &Path, plan: &SweepPlan<'_>) -> SweepReport {
    let mut report = SweepReport {
        dir: dir.to_owned(),
        dry_run: plan.dry_run,
        refused: None,
        skipped: None,
        profiles: Vec::new(),
        removed: 0,
        bytes: 0,
    };
    match guard::admit(dir, plan.root, plan.home) {
        Err(why) => report.refused = Some(why),
        // Исключительный замок каталога держится до конца удаления; журнал читается под ним: общий
        // замок отпускают после записи журнала, и ничего недозаписанного чистка не увидит.
        Ok((canonical, profiles)) => match inuse::exclusive(&canonical) {
            Err(why) => report.skipped = Some(why),
            Ok(_building) => {
                let journal = used::load(&canonical);
                let judge = Judge {
                    journal: &journal,
                    window: plan.window_days.saturating_mul(DAY),
                    now: plan.now,
                    dry_run: plan.dry_run,
                };
                report.profiles = profiles
                    .iter()
                    .map(|profile| clean_profile(profile, &judge))
                    .collect();
                report.removed = report.profiles.iter().map(|profile| profile.removed).sum();
                report.bytes = report.profiles.iter().map(|profile| profile.bytes).sum();
            }
        },
    }
    report
}

impl SweepReport {
    fn skipped_profiles(&self) -> impl Iterator<Item = &Profile> {
        self.profiles
            .iter()
            .filter(|profile| profile.skipped.is_some())
    }

    fn failed(&self) -> usize {
        self.profiles
            .iter()
            .map(|profile| profile.failed.len())
            .sum()
    }

    /// Чистка прошла целиком: каталог допущен и не пропущен, ни один профиль не пропущен (занятый
    /// замок пробуют снова в следующий раз, не дожидаясь часа).
    fn settled(&self) -> bool {
        self.refused.is_none() && self.skipped.is_none() && self.skipped_profiles().next().is_none()
    }

    /// Нечего сказать: ничего не удалено и не пропущено, отказа и сбоев нет.
    fn quiet(&self) -> bool {
        self.settled() && self.removed == 0 && self.failed() == 0
    }

    /// Строка отчёта: `sweep: <каталог>: removed N entries, X MB; skipped …` либо `refused …`.
    pub(crate) fn line(&self) -> String {
        let dir = self.dir.display();
        if let Some(why) = &self.refused {
            return format!("sweep: {dir}: refused: {why}");
        }
        if let Some(why) = &self.skipped {
            return format!("sweep: {dir}: skipped ({why})");
        }
        let verb = if self.dry_run {
            "would remove"
        } else {
            "removed"
        };
        let mut line = format!(
            "sweep: {dir}: {verb} {} entries, {} MB",
            self.removed,
            self.bytes.div_ceil(1 << 20)
        );
        for profile in self.skipped_profiles() {
            let why = profile.skipped.as_deref().unwrap_or_default();
            line.push_str(&format!("; skipped {} ({why})", profile.name));
        }
        if self.failed() > 0 {
            let first = self
                .profiles
                .iter()
                .find_map(|profile| profile.failed.first())
                .map_or("", String::as_str);
            line.push_str(&format!("; {} not removed (first: {first})", self.failed()));
        }
        line
    }

    /// Объект каталога для машинного ответа.
    pub(crate) fn as_json(&self) -> String {
        let profiles: Vec<String> = self
            .profiles
            .iter()
            .map(|profile| {
                let failed: Vec<String> = profile.failed.iter().map(|f| format::string(f)).collect();
                format!(
                    "{{\"name\":{},\"removed\":{},\"bytes\":{},\"kept\":{},\"skipped\":{},\"failed\":[{}]}}",
                    format::string(&profile.name),
                    profile.removed,
                    profile.bytes,
                    profile.kept,
                    outcome::optional(profile.skipped.as_deref()),
                    failed.join(",")
                )
            })
            .collect();
        format!(
            "{{\"dir\":{},\"refused\":{},\"skipped\":{},\"removed\":{},\"bytes\":{},\"profiles\":[{}]}}",
            format::string(&self.dir.display().to_string()),
            outcome::optional(self.refused.as_deref()),
            outcome::optional(self.skipped.as_deref()),
            self.removed,
            self.bytes,
            profiles.join(",")
        )
    }
}

/// Дописывает в журнал каталога `dir` хэши, названные текстом `log` — журналом шага (JSON cargo).
/// Журнал пишется и при выключенной чистке. Сбой — строка на stderr, не отказ. Текст читает
/// вызывающий: модуль чистки не входит в цикл модулей калитки и слоя доступа.
pub(crate) fn record_log(dir: &Path, log: &str, keep_days: Option<u64>) {
    let hashes = used::used_hashes(log);
    if hashes.is_empty() {
        return;
    }
    let retain = keep_days
        .unwrap_or(UNKEYED_DAYS)
        .saturating_mul(2)
        .saturating_mul(DAY);
    if let Err(why) = used::record(dir, &hashes, now(), retain) {
        eprintln!(
            "sweep: the usage journal of {} is not written: {why}",
            dir.display()
        );
    }
}

/// Отметка последней чистки каталога: секунды Unix; нет отметки — чистка причитается.
fn due(dir: &Path, now: u64) -> bool {
    let last = fs::read_to_string(dir.join(used::JOURNAL_DIR).join(MARK))
        .ok()
        .and_then(|text| text.trim().parse::<u64>().ok());
    last.is_none_or(|last| now.saturating_sub(last) >= HOUR)
}

fn stamp(dir: &Path, now: u64) -> std::io::Result<()> {
    let place = dir.join(used::JOURNAL_DIR);
    fs::create_dir_all(&place)?;
    fs::write(place.join(MARK), format!("{now}\n"))
}

/// Домашний каталог из окружения: объемлющий его каталог сборки не чистится.
pub(crate) fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// Чистка после сборок команды: каталоги `dirs`, где в ней шла JSON-сборка dacc; не чаще раза в час на
/// каталог; ключа нет — ничего. Отчёт — на stderr (stdout и вердикт команды не затронуты).
pub(crate) fn finish(dirs: &[PathBuf], tree: &Tree) {
    let Some(window_days) = tree.keep_days else {
        return;
    };
    let now = now();
    let home = home();
    let mut seen = BTreeSet::new();
    for dir in dirs {
        if !seen.insert(dir.as_path()) || !due(dir, now) {
            continue;
        }
        let plan = SweepPlan {
            window_days,
            now,
            dry_run: false,
            root: &tree.root,
            home: home.as_deref(),
        };
        let report = sweep_marked(dir, &plan);
        if !report.quiet() {
            eprintln!("{}", report.line());
        }
    }
}

/// Чистит каталог и ставит отметку часа, если чистка прошла целиком или каталог отказан: отказ строкой раз
/// в час, а не в каждом прогоне. Пропуск по занятому замку отметки не ставит: его пробуют снова. Сухой
/// прогон отметки не ставит. Каталог, которого нет, отметки не получает: создавать его незачем.
pub(crate) fn sweep_marked(dir: &Path, plan: &SweepPlan<'_>) -> SweepReport {
    let report = sweep_dir(dir, plan);
    let refused_but_there = report.refused.is_some() && dir.is_dir();
    if (report.settled() || refused_but_there) && !plan.dry_run {
        if let Err(error) = stamp(dir, plan.now) {
            eprintln!(
                "sweep: the mark of {} is not written: {error}",
                dir.display()
            );
        }
    }
    report
}

/// Каталоги сборки с журналом использования среди `bases` и их прямых детей (`target`, `target/gate`,
/// `target/gate-land`…): каталог без журнала dacc не называет.
pub(crate) fn known_dirs(bases: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = BTreeSet::new();
    for base in bases {
        let mut candidates = vec![base.clone()];
        if let Ok(listing) = fs::read_dir(base) {
            candidates.extend(listing.flatten().map(|entry| entry.path()));
        }
        for candidate in candidates {
            // Ссылка на каталог с журналом тоже называется: чистка её откажет, а команда скажет об отказе.
            if candidate.is_dir()
                && candidate
                    .join(used::JOURNAL_DIR)
                    .join(used::JOURNAL_FILE)
                    .is_file()
            {
                found.insert(candidate);
            }
        }
    }
    found.into_iter().collect()
}
