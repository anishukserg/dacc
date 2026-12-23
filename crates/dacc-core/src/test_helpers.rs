//! Каталоги сценариев тестов: один страж на все крейты (признак `test-helpers`).
//!
//! Тест кладёт файлы сценария в каталог `<корень>/dacc-<имя>-<pid>`. Страж убирает его,
//! когда сценарий прошёл, и оставляет для разбора, когда тест упал. Каталог убитого прогона
//! (SIGKILL, таймаут) Drop не убирает: его убирает следующее создание каталога того же
//! имени, поэтому на имя остаётся не больше одного каталога мёртвого процесса.
//!
//! Модуль не входит в публичный интерфейс: им пользуются только тесты рабочего пространства.
//! Тесты стража (`tests/scenario_dir.rs`) идут только с признаком `test-helpers`: без него
//! (`-p dacc-core`) их нет в прогоне, а мутанты этого файла исключены в `.cargo/mutants.toml`.
//!
//! Граница: живость pid судится по `/proc/<pid>` в одном пространстве pid. Процесс в
//! контейнере со своим пространством pid и общим корнем с хостом видит чужие pid мёртвыми и
//! убрал бы каталог живого теста.

use std::fs;
use std::ops::Deref;
use std::path::{Path, PathBuf};

/// Каталог сценария теста; удаляется с значением, если тест не упал.
#[derive(Debug)]
pub struct ScenarioDir {
    path: PathBuf,
}

impl ScenarioDir {
    /// Свежий каталог `<корень>/dacc-<имя>-<pid>`. Перед созданием убираются каталоги того же
    /// имени от мёртвых процессов и остаток этого pid, если им уже пользовался прошлый запуск.
    ///
    /// # Panics
    ///
    /// Если корень или каталог не создаётся: тест без своего каталога продолжать нельзя.
    #[expect(
        clippy::expect_used,
        reason = "помощник тестов: без каталога тест не идёт"
    )]
    #[must_use]
    pub fn new(root: &Path, name: &str) -> ScenarioDir {
        sweep_dead(root, name);
        let path = root.join(format!("dacc-{name}-{}", std::process::id()));
        drop(fs::remove_dir_all(&path));
        fs::create_dir_all(&path).expect("каталог сценария не создан");
        ScenarioDir { path }
    }

    /// То же в системном каталоге временных файлов: для юнит-тестов, которым корень сборки не
    /// выдан, и сценариев, которым нужен путь вне рабочего пространства.
    #[must_use]
    pub fn in_temp(name: &str) -> ScenarioDir {
        ScenarioDir::new(&std::env::temp_dir(), name)
    }

    /// Путь каталога.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Deref for ScenarioDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        self.path()
    }
}

impl AsRef<Path> for ScenarioDir {
    fn as_ref(&self) -> &Path {
        self
    }
}

impl Drop for ScenarioDir {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            drop(fs::remove_dir_all(&self.path));
        }
    }
}

/// Убирает в `root` каталоги `dacc-<имя>-<pid>` мёртвых процессов. Имя целиком: остаток после
/// `dacc-<имя>-` обязан быть числом, поэтому `dacc-<имя>-<другое>-<pid>` не задевается.
fn sweep_dead(root: &Path, name: &str) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let prefix = format!("dacc-{name}-");
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        let Some(pid) = file_name
            .to_str()
            .and_then(|text| text.strip_prefix(prefix.as_str()))
            .filter(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|rest| rest.parse::<u32>().ok())
        else {
            continue;
        };
        if !is_alive(pid) {
            drop(fs::remove_dir_all(entry.path()));
        }
    }
}

/// Жив ли процесс `pid`. Linux судит по `/proc/<pid>`; на других ОС ответ «жив»: уборка
/// пропускается, чужой каталог не задевается.
fn is_alive(pid: u32) -> bool {
    if cfg!(target_os = "linux") {
        Path::new("/proc").join(pid.to_string()).exists()
    } else {
        true
    }
}

/// Каталог сценария в каталоге сборки тестов (`CARGO_TARGET_TMPDIR` крейта интеграционных
/// тестов): так сценарии лежат под `target`, а не в системном каталоге временных файлов.
/// Переменную раскрывает вызывающий крейт, поэтому это макрос, а не функция.
#[macro_export]
#[doc(hidden)]
macro_rules! target_scenario_dir {
    ($name:expr) => {
        $crate::test_helpers::ScenarioDir::new(
            ::std::path::Path::new(env!("CARGO_TARGET_TMPDIR")),
            $name,
        )
    };
}
