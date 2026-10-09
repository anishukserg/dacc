//! Драйвер слияния журнала (решение 57): `cargo dacc journal merge <base>
//! <ours> <theirs>` — git передаёт `%O %A %B`.
//!
//! Журнал только дописывается, поэтому слияние двух веток — это дописывание
//! добавок второй ветки в конец первой: `ours + theirs[base.len()..]`. Стратегия
//! `union` git для этого не годится: она сливает построчно, и общие строки двух
//! добавок (`[[events]]`, одинаковое `at`) сливаются в одну — таблица теряет
//! заголовок или ломается префикс.
//!
//! Драйвер ничего не портит. Если база не префикс одной из сторон (история
//! переписана) или результат не читается как журнал, файл `ours` остаётся как
//! был, а код возврата 1 заставляет git записать конфликт. Повторы события в
//! двух ветках — не забота драйвера: свёртка называет их, а `void` чинит.
//!
//! Драйвер подключает `hooks install`: строка `merge=dacc-journal` в
//! `.gitattributes` и настройка `merge.dacc-journal.driver` в репозитории. Без
//! настроенного драйвера (клон, где установка не запускалась) git откатывается
//! к обычному слиянию и показывает конфликт.

use std::ffi::OsString;
use std::fs;
use std::path::Path;

/// Результат слияния байтов или `None`, если слить нельзя.
fn merged(base: &[u8], ours: &[u8], theirs: &[u8]) -> Option<Vec<u8>> {
    if !ours.starts_with(base) || !theirs.starts_with(base) {
        return None;
    }
    let added = &theirs[base.len()..];
    let mut out = ours.to_vec();
    if !added.is_empty() {
        if !out.is_empty() && !out.ends_with(b"\n") {
            out.push(b'\n');
        }
        out.extend_from_slice(added);
    }
    Some(out)
}

/// `cargo dacc journal merge <base> <ours> <theirs>`.
pub fn run(args: &[OsString]) -> u8 {
    let [base, ours, theirs] = args else {
        eprintln!("journal merge: <base> <ours> <theirs>");
        crate::outcome::refused(crate::code::USAGE, "journal merge <base> <ours> <theirs>");
        return 2;
    };
    let (ours, theirs) = (Path::new(ours), Path::new(theirs));
    let read = |path: &Path| fs::read(path);
    let (Ok(base), Ok(mine), Ok(other)) = (read(Path::new(base)), read(ours), read(theirs)) else {
        eprintln!("journal merge: a version is not readable");
        return 1;
    };
    let Some(result) = merged(&base, &mine, &other) else {
        eprintln!("journal merge: the base is not a prefix of both versions");
        return 1;
    };
    if result == mine {
        return 0;
    }
    if fs::write(ours, &result).is_err() {
        // Запись могла остаться частичной: возвращаем свою версию.
        let _ = fs::write(ours, &mine);
        eprintln!("journal merge: the result is not written");
        return 1;
    }
    let readable =
        matches!(dacc_journal::read_file(ours), Ok((_, violations)) if violations.is_empty());
    if !readable {
        let _ = fs::write(ours, &mine);
        eprintln!("journal merge: the merged journal does not parse");
        return 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::merged;

    #[test]
    fn appends_the_added_part_of_theirs() {
        let out = merged(b"a\n", b"a\nb\n", b"a\nc\n").expect("слияние");
        assert_eq!(out, b"a\nb\nc\n");
    }

    #[test]
    fn inserts_a_newline_when_ours_lacks_one() {
        let out = merged(b"a\n", b"a\nb", b"a\nc\n").expect("слияние");
        assert_eq!(out, b"a\nb\nc\n");
    }

    #[test]
    fn a_rewritten_base_does_not_merge() {
        assert!(merged(b"a\n", b"x\n", b"a\nc\n").is_none());
        assert!(merged(b"a\n", b"a\nb\n", b"x\n").is_none());
    }

    #[test]
    fn nothing_added_by_theirs_keeps_ours() {
        assert_eq!(
            merged(b"a\n", b"a\nb\n", b"a\n").expect("слияние"),
            b"a\nb\n"
        );
    }
}
