//! Хэш единицы, чьё имя файла в сообщении cargo хэша не несёт (ADR-2026-086, п. «Первое», правка круга 1).
//! Бинарь и пример cargo выкладывает без хэша (`debug/<имя>`, `debug/examples/<имя>`), а единица
//! живёт под хэшем: `deps/<имя>-<хэш>`, `examples/<имя>-<хэш>`, `.fingerprint/<пакет>-<хэш>`. Хэш берётся,
//! по убыванию точности, от соседа с тем же файлом (жёсткая ссылка: тот же `(dev, ino)`) или, когда
//! ссылки нет (cargo скопировал файл), от всех `.fingerprint/<пакет>-<хэш>/bin-<цель>` пакета и цели
//! сообщения: лишние кандидаты оставляют лишнее, а не удаляют нужное. Не видны: dylib и cdylib path-пакетов
//! без хэша и записи `doc` (`l-build-dir-sweep-scope`).

use super::form::unit_hash;
use crate::json_read::Value;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;

/// Подкаталог примеров: его файлы лежат рядом со своими жёсткими ссылками.
const EXAMPLES: &str = "examples";

/// Хэши единицы по пути `path` из `filenames` или `executable` сообщения `message` без хэша в имени.
pub(super) fn bare_hashes(message: &Value, path: &Path) -> Vec<String> {
    let linked = hard_linked(path);
    if linked.is_empty() {
        declared(message, path)
    } else {
        linked
    }
}

/// Каталог примеров?
fn is_examples(dir: &Path) -> bool {
    dir.file_name().is_some_and(|name| name == EXAMPLES)
}

/// Имя файла `<имя>-<хэш>` без расширения: имя и хэш.
fn split_hashed(file: &OsStr) -> Option<(&str, &str)> {
    let file = file.to_str()?;
    let hash = unit_hash(file)?;
    Some((file.strip_suffix(hash)?.strip_suffix('-')?, hash))
}

/// Есть ли в каталоге `dir` хоть один из файлов `names`.
fn holds_any(dir: &Path, names: &[String]) -> bool {
    names.iter().any(|name| dir.join(name).exists())
}

/// Один и тот же файл: общие устройство и номер.
fn same_file(left: &fs::Metadata, right: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        left.dev() == right.dev() && left.ino() == right.ino()
    }
    #[cfg(not(unix))]
    {
        let _ = (left, right);
        false
    }
}

/// Соседи файла `path` вида `<имя с подчёркиваниями>-<хэш>` в `deps` (в `examples` — рядом) с тем же файлом.
fn hard_linked(path: &Path) -> Vec<String> {
    let (Some(name), Some(parent)) = (path.file_name().and_then(|n| n.to_str()), path.parent())
    else {
        return Vec::new();
    };
    let Ok(meta) = fs::symlink_metadata(path) else {
        return Vec::new();
    };
    if !meta.is_file() {
        return Vec::new();
    }
    let dir = if is_examples(parent) {
        parent.to_owned()
    } else {
        parent.join("deps")
    };
    let Ok(listing) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in listing.flatten() {
        let file = entry.file_name();
        let Some((stem, hash)) = split_hashed(&file) else {
            continue;
        };
        let named = stem == name || stem == name.replace('-', "_");
        if named && fs::symlink_metadata(entry.path()).is_ok_and(|other| same_file(&meta, &other)) {
            found.push(hash.to_owned());
        }
    }
    found
}

/// Название пакета из `package_id`: `…#<имя>@<версия>`, `…/<имя>#<версия>` либо старое `<имя> <версия> (…)`.
fn package_name(id: &str) -> Option<&str> {
    match id.split_once('#') {
        Some((source, tail)) => match tail.split_once('@') {
            Some((name, _)) => Some(name),
            None => source
                .rsplit('/')
                .next()
                .map(|last| last.split_once('?').map_or(last, |(name, _)| name)),
        },
        None => id.split_whitespace().next(),
    }
}

/// Все `.fingerprint/<пакет>-<хэш>` профиля с файлом `bin-<цель>` (`example-<цель>` у примера): пакет и цель названы
/// сообщением. Профиль — каталог файла, у примера — каталог выше `examples`.
fn declared(message: &Value, path: &Path) -> Vec<String> {
    let target = message.get("target");
    let name = target.and_then(|t| t.get("name")).and_then(Value::as_str);
    let kind = target
        .and_then(|t| t.get("kind"))
        .and_then(Value::as_array)
        .and_then(<[Value]>::first)
        .and_then(Value::as_str);
    let package = message
        .get("package_id")
        .and_then(Value::as_str)
        .and_then(package_name);
    let (Some(name), Some(package), Some(prefix)) = (
        name,
        package,
        kind.filter(|kind| matches!(*kind, "bin" | "example")),
    ) else {
        return Vec::new();
    };
    let Some(parent) = path.parent() else {
        return Vec::new();
    };
    let profile = if is_examples(parent) {
        parent.parent()
    } else {
        Some(parent)
    };
    let Some(Ok(listing)) = profile.map(|dir| fs::read_dir(dir.join(super::guard::FINGERPRINT)))
    else {
        return Vec::new();
    };
    let marks = [
        format!("{prefix}-{name}"),
        format!("{prefix}-{}", name.replace('-', "_")),
    ];
    let mut found = Vec::new();
    for entry in listing.flatten() {
        let file = entry.file_name();
        let Some((stem, hash)) = split_hashed(&file) else {
            continue;
        };
        if stem == package && holds_any(&entry.path(), &marks) {
            found.push(hash.to_owned());
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sweep::record_log;
    use crate::sweep::tests::Build;
    use crate::sweep::used::{load, used_hashes};

    const LINKED: &str = "1111111111111111";
    const STALE: &str = "2222222222222222";
    const EXAMPLE: &str = "3333333333333333";
    const COPY_A: &str = "4444444444444444";
    const COPY_B: &str = "5555555555555555";
    const OTHER: &str = "6666666666666666";
    const LIB: &str = "7777777777777777";

    /// Сообщение cargo об артефакте бинаря `my-bin` пакета `my-pkg` (или примера `my-ex`) по пути `path`.
    fn artifact(kind: &str, name: &str, path: &Path) -> String {
        let path = path.display();
        format!(
            "{{\"reason\":\"compiler-artifact\",\"package_id\":\"path+file:///src/my-pkg#0.1.0\",\"target\":{{\"kind\":[\"{kind}\"],\"name\":\"{name}\"}},\"filenames\":[\"{path}\"],\"executable\":\"{path}\",\"fresh\":true}}\n"
        )
    }

    fn lay(path: &Path) {
        fs::create_dir_all(path.parent().expect("родитель")).expect("каталог");
        fs::write(path, "x").expect("файл");
    }

    #[test]
    fn a_binary_without_a_hash_takes_the_hash_of_its_hard_linked_neighbour_and_it_reaches_the_journal(
    ) {
        let scratch = Build::bare("linked-bin");
        let debug = scratch.dir.join("debug");
        let hashed = debug.join(format!("deps/my_bin-{LINKED}"));
        lay(&hashed);
        // Другой файл с тем же именем, но не ссылка: хэш чужой сборки не называется.
        lay(&debug.join(format!("deps/my_bin-{STALE}")));
        let bare = debug.join("my-bin");
        fs::hard_link(&hashed, &bare).expect("жёсткая ссылка");
        // Запасной путь не нужен, пока ссылка найдена: отпечатки пакета лишнего не добавляют.
        lay(&debug.join(format!(".fingerprint/my-pkg-{OTHER}/bin-my-bin")));
        let log = artifact("bin", "my-bin", &bare);
        assert_eq!(
            used_hashes(&log),
            [LINKED].map(str::to_owned).into_iter().collect()
        );
        record_log(&scratch.dir, &log, Some(3));
        let journal = load(&scratch.dir);
        assert!(journal.contains_key(LINKED), "{journal:?}");
        assert!(!journal.contains_key(STALE), "{journal:?}");
        assert!(!journal.contains_key(OTHER), "{journal:?}");
    }

    #[test]
    fn an_example_takes_the_hash_of_its_neighbour_in_examples() {
        let scratch = Build::bare("linked-example");
        let examples = scratch.dir.join("debug/examples");
        let hashed = examples.join(format!("my_ex-{EXAMPLE}"));
        lay(&hashed);
        let bare = examples.join("my-ex");
        fs::hard_link(&hashed, &bare).expect("жёсткая ссылка");
        let found = used_hashes(&artifact("example", "my-ex", &bare));
        assert_eq!(found, [EXAMPLE].map(str::to_owned).into_iter().collect());
    }

    #[test]
    fn a_copy_without_a_link_falls_back_to_the_fingerprints_of_the_package_and_the_target() {
        let scratch = Build::bare("copied-bin");
        let debug = scratch.dir.join("debug");
        let bare = debug.join("my-bin");
        lay(&bare);
        lay(&debug.join(format!("deps/my_bin-{STALE}")));
        for hash in [COPY_A, COPY_B] {
            lay(&debug.join(format!(".fingerprint/my-pkg-{hash}/bin-my-bin")));
        }
        // Не тот пакет, не тот вид цели, не та цель — не называются.
        lay(&debug.join(format!(".fingerprint/other-{OTHER}/bin-my-bin")));
        lay(&debug.join(format!(".fingerprint/my-pkg-{LIB}/lib-my-pkg")));
        lay(&debug.join(format!(".fingerprint/my-pkg-{LINKED}/bin-another")));
        let found = used_hashes(&artifact("bin", "my-bin", &bare));
        let expected = [COPY_A, COPY_B].map(str::to_owned).into_iter().collect();
        assert_eq!(found, expected);
    }

    #[test]
    fn a_copied_example_falls_back_to_the_example_fingerprints() {
        let scratch = Build::bare("copied-example");
        let debug = scratch.dir.join("debug");
        let bare = debug.join("examples/my-ex");
        lay(&bare);
        lay(&debug.join(format!(".fingerprint/my-pkg-{EXAMPLE}/example-my-ex")));
        lay(&debug.join(format!(".fingerprint/my-pkg-{OTHER}/bin-my-ex")));
        let found = used_hashes(&artifact("example", "my-ex", &bare));
        assert_eq!(found, [EXAMPLE].map(str::to_owned).into_iter().collect());
    }

    #[test]
    fn what_cannot_be_matched_names_nothing() {
        let scratch = Build::bare("unmatched");
        let debug = scratch.dir.join("debug");
        // Файла нет, отпечатков нет.
        let missing = debug.join("my-bin");
        assert!(used_hashes(&artifact("bin", "my-bin", &missing)).is_empty());
        // dylib path-пакета без хэша: вид цели не бинарь — ограничение названо.
        let dylib = debug.join("deps/libmy_dylib.so");
        lay(&dylib);
        lay(&debug.join(format!(".fingerprint/my-pkg-{COPY_A}/dylib-my-dylib")));
        assert!(used_hashes(&artifact("dylib", "my-dylib", &dylib)).is_empty());
    }

    #[test]
    fn the_package_name_is_read_from_every_form_of_a_package_id() {
        for (id, name) in [
            ("path+file:///src/my-pkg#0.1.0", "my-pkg"),
            ("path+file:///src/dir#my-pkg@0.1.0", "my-pkg"),
            (
                "registry+https://github.com/rust-lang/crates.io-index#serde@1.0.0",
                "serde",
            ),
            ("my-pkg 0.1.0 (path+file:///src/my-pkg)", "my-pkg"),
            ("git+https://example.com/org/my-pkg#0.1.0", "my-pkg"),
            (
                "git+https://example.com/org/my-pkg?branch=main#0.1.0",
                "my-pkg",
            ),
            (
                "git+https://example.com/org/repo?rev=abc#my-pkg@0.1.0",
                "my-pkg",
            ),
        ] {
            assert_eq!(package_name(id), Some(name), "{id}");
        }
    }
}
