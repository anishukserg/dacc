//! Перезапуск build.rs потребителя: от чего зависит порождение. Как только
//! build.rs объявил хоть один `cargo::rerun-if-changed`, Cargo перестаёт следить
//! за всем пакетом, поэтому объявлено должно быть всё, что читает скан, — иначе
//! удалённая разметка кода оставит в сборке устаревшую константу.

use std::path::{Path, PathBuf};

/// Коммит, из которого собран реестр; вне репозитория git — неизвестен.
pub(crate) fn commit_constant(dir: &Path) -> String {
    let commit = git_output(dir, &["rev-parse", "HEAD"]).unwrap_or_default();
    format!(
        "/// The git commit this registry was built from.\npub static COMMIT: &str = {commit:?};\n"
    )
}

/// Объявляет Cargo перезапуск build.rs при изменении `path`. Для каталога
/// Cargo сравнивает время изменения всех файлов внутри.
pub(crate) fn declare_rerun(path: &Path) {
    println!("cargo::rerun-if-changed={}", path.display());
}

/// Необязательные каталоги и файл реестра: отсутствующий — пустой вид записей (решение 75), и
/// объявлять его нельзя. `adr` обязателен и объявляется всегда.
const OPTIONAL_PATHS: [&str; 14] = [
    "rfc",
    "thrust",
    "slice",
    "work",
    "obligation",
    "limitation",
    "upgrade",
    "invariant",
    "review",
    "guarantee",
    "level",
    "admission",
    "journal",
    "journal.toml",
];

/// От чего зависит порождение реестра: каталоги и журнал реестра (относительно
/// `registry_dir`, а не текущего каталога), сканируемые исходники и состояние
/// репозитория, от которого зависит `COMMIT`.
///
/// Отсутствующий путь Cargo считает изменённым при каждой сборке, и `build.rs` перезапускался бы
/// всякий раз. Поэтому отсутствующие каталоги и файл не объявляются, а появление любого из них
/// ловит наблюдение за каталогом реестра ниже: создание записи в нём меняет время каталога.
pub(crate) fn registry_rerun_paths(registry_dir: &Path, src_dirs: &[&Path]) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = vec![registry_dir.join("adr")];
    paths.extend(
        OPTIONAL_PATHS
            .iter()
            .map(|name| registry_dir.join(name))
            .filter(|path| path.exists()),
    );
    // Ручные модули реестра читает проверка обхода: правка любого из них,
    // как и новый файл, перезапускает скан (работа w-registry-bypass). Он же ловит
    // появление необязательного каталога, которого ещё нет.
    paths.push(registry_dir.to_path_buf());
    // Каталога правил может не быть, а отсутствующий путь Cargo считает всегда
    // изменённым; появление каталога ловит наблюдение за каталогом реестра.
    let rules = registry_dir.join("rule");
    if rules.is_dir() {
        paths.push(rules);
    }
    // Снимок рабочего пространства: его правка перезапускает скан. Отсутствующий
    // файл Cargo считает всегда изменённым, поэтому имя объявляется, лишь когда
    // файл есть; появление файла ловит наблюдение за каталогом реестра выше.
    let snapshot = registry_dir.join(crate::workspace::FILE);
    if snapshot.is_file() {
        paths.push(snapshot);
    }
    // Каталог компонентов необязателен (реестр без снимка обходится без него):
    // отсутствующий каталог не объявляется по той же причине.
    let components = registry_dir.join(crate::component::DIR);
    if components.is_dir() {
        paths.push(components);
    }
    // Каталог входящих необязателен по той же причине, что и компонентов.
    let intakes = registry_dir.join(crate::plan::INTAKE_DIR);
    if intakes.is_dir() {
        paths.push(intakes);
    }
    paths.extend(src_dirs.iter().map(|dir| dir.to_path_buf()));
    paths.extend(head_rerun_paths(registry_dir));
    paths
}

/// Вывод git в `dir`: `None`, если git не запустился, отказал (вне репозитория)
/// или ничего не напечатал.
fn git_output(dir: &Path, args: &[&str]) -> Option<String> {
    let output = std::process::Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .ok()
        .filter(|output| output.status.success())?;
    Some(String::from_utf8_lossy(&output.stdout).trim().to_owned()).filter(|text| !text.is_empty())
}

/// Путь внутри каталога репозитория, как его разрешает git: в связанном
/// рабочем дереве `HEAD` лежит в каталоге рабочего дерева, а ссылки и
/// `packed-refs` — в общем каталоге.
fn git_path(dir: &Path, name: &str) -> Option<PathBuf> {
    let path = PathBuf::from(git_output(dir, &["rev-parse", "--git-path", name])?);
    Some(if path.is_relative() {
        dir.join(path)
    } else {
        path
    })
}

/// Файлы, которые меняет коммит: `HEAD`, ветка, на которую он указывает, и
/// `packed-refs`. Вне репозитория — пусто. Cargo считает отсутствующий файл
/// всегда изменённым и перезапускал бы скан на каждой сборке, поэтому вместо
/// отсутствующего файла (ветка лежит только в `packed-refs`) следим за ближайшим
/// существующим предком: новый коммит создаст файл внутри него.
pub(crate) fn head_rerun_paths(dir: &Path) -> Vec<PathBuf> {
    let Some(head) = git_path(dir, "HEAD") else {
        return Vec::new();
    };
    let mut paths = vec![head];
    if let Some(branch) = git_output(dir, &["symbolic-ref", "-q", "HEAD"]) {
        paths.extend(git_path(dir, &branch));
    }
    paths.extend(git_path(dir, "packed-refs"));
    paths
        .iter()
        .filter_map(|path| path.ancestors().find(|ancestor| ancestor.exists()))
        .map(Path::to_path_buf)
        .collect()
}

#[cfg(test)]
#[path = "rerun_tests.rs"]
mod rerun_tests;
