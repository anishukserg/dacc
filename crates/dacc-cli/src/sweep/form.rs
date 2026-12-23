//! Формы имён, которые чистка вправе трогать (ADR-2026-086, п. «Первое», «Третье», «Шестое»).
//! Имя не той формы чистка не удаляет и не считает: файлы корня профиля, посторонние каталоги и
//! всё, что назвал не cargo, остаётся на месте.

use std::path::Path;

/// Длина хэша единицы: 16 шестнадцатеричных знаков.
const HASH_LEN: usize = 16;

/// Длина хэша каталога инкрементальной сборки: 13 знаков base36.
const INCREMENTAL_LEN: usize = 13;

/// Хэш единицы в имени записи `<имя>-<16 hex>[.<расширение>…]`: часть имени до первой точки,
/// после последнего «-». Имя другой формы — `None`.
pub(crate) fn unit_hash(entry: &str) -> Option<&str> {
    let stem = entry.split('.').next()?;
    let (name, hash) = stem.rsplit_once('-')?;
    let hex =
        hash.len() == HASH_LEN && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    (!name.is_empty() && hex).then_some(hash)
}

/// Имя каталога инкрементальной сборки: `<крейт>-<13 знаков base36>`, без точки.
pub(super) fn is_incremental(entry: &str) -> bool {
    entry.rsplit_once('-').is_some_and(|(name, hash)| {
        !name.is_empty()
            && !entry.contains('.')
            && hash.len() == INCREMENTAL_LEN
            && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'z'))
    })
}

/// Хэши единиц, названные путём из сообщения cargo: последнее звено пути (файл `deps/lib<имя>-<хэш>.rmeta`)
/// и звено `build/<пакет>-<хэш>` — хэш запуска или компиляции скрипта сборки стоит в каталоге, а не в имени
/// файла (`…/build/<пакет>-<хэш>/build-script-build`, `out_dir` с хвостом `/out`).
pub(super) fn path_hashes(path: &str) -> Vec<String> {
    let parts: Vec<&str> = Path::new(path)
        .components()
        .filter_map(|part| part.as_os_str().to_str())
        .collect();
    let mut found = Vec::new();
    for (at, part) in parts.iter().enumerate() {
        let last = at + 1 == parts.len();
        let under_build = at > 0 && parts.get(at - 1) == Some(&"build");
        if last || under_build {
            if let Some(hash) = unit_hash(part) {
                found.push(hash.to_owned());
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_unit_name_carries_sixteen_hex_after_the_last_dash_before_the_first_dot() {
        for (name, hash) in [
            ("proc-macro2-d7efd0864305cef4", "d7efd0864305cef4"),
            ("libsyn-0123456789abcdef.rmeta", "0123456789abcdef"),
            ("dacc-0123456789abcdef.1a2b3c.rcgu.o", "0123456789abcdef"),
            ("tests-0123456789abcdef", "0123456789abcdef"),
        ] {
            assert_eq!(unit_hash(name), Some(hash), "{name}");
        }
        for name in [
            "libsyn.rmeta",
            "-0123456789abcdef",
            "syn-0123456789abcde",
            "syn-0123456789abcdeff",
            "syn-0123456789ABCDEF",
            "syn-0123456789abcdeg",
            ".cargo-lock",
            "CACHEDIR.TAG",
            "dacc-run",
            "",
        ] {
            assert_eq!(unit_hash(name), None, "{name}");
        }
    }

    #[test]
    fn an_incremental_name_is_a_crate_and_thirteen_base36_signs() {
        assert!(is_incremental("dacc_scan-0e4y368fvo64a"));
        assert!(is_incremental("a-b-0e4y368fvo64a"));
        for name in [
            "dacc_scan-0e4y368fvo64",
            "dacc_scan-0e4y368fvo64A",
            "-0e4y368fvo64a",
            "dacc_scan.lock-0e4y368fvo64a",
            "dacc_scan",
        ] {
            assert!(!is_incremental(name), "{name}");
        }
    }

    #[test]
    fn a_path_names_the_hash_of_its_file_and_of_the_build_directory_under_build() {
        let h1 = "220614633fd3340e";
        let h2 = "d7efd0864305cef4";
        assert_eq!(
            path_hashes(&format!("/t/debug/deps/libsyn-{h1}.rlib")),
            [h1]
        );
        assert_eq!(
            path_hashes(&format!(
                "/t/debug/build/proc-macro2-{h1}/build-script-build"
            )),
            [h1]
        );
        assert_eq!(
            path_hashes(&format!("/t/debug/build/proc-macro2-{h2}/out")),
            [h2]
        );
        // Звено с хэшем вне `build/` и не последнее не называет единицу.
        assert!(path_hashes(&format!("/t/x-{h1}/debug/bin")).is_empty());
        assert!(path_hashes("/t/debug/dacc").is_empty());
    }
}
