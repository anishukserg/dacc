//! Время записи против журнала (правка круга 1 работы w-build-dir-sweep): запись судится по самому
//! новому времени внутри неё, и свежий файл спасает запись, о которой журнал помнит давно.

use super::*;

#[test]
fn a_fresh_file_saves_an_entry_the_journal_remembers_long_ago() {
    let build = Build::new("fresh-known");
    let saved = unit(&build, USED, 60);
    let at_edge = unit(&build, EDGE, SECS);
    let gone = unit(&build, OLD, SECS + 1);
    build.journal(&[(USED, SECS * 2), (EDGE, SECS * 2), (OLD, SECS * 2)]);
    build.sweep(false);
    assert_eq!(
        living(&saved),
        4,
        "журнал знает давно, файл свежий: сборка вне dacc"
    );
    assert_eq!(
        living(&at_edge),
        4,
        "ровно окно по времени записи — остаётся"
    );
    assert_eq!(
        living(&gone),
        0,
        "журнал знает давно, и на секунду старше окна файл"
    );
}

#[test]
fn a_directory_is_judged_by_its_newest_file_and_not_by_its_own_time() {
    let build = Build::new("dir-newest");
    // Каталоги `.fingerprint` и `build`: cargo перезаписывает файлы внутри, время каталога остаётся.
    let live = unit(&build, YOUNG, SECS + 10);
    build.file(&format!(".fingerprint/syn-{YOUNG}/fresh"), 60);
    build.file(&format!("build/syn-{YOUNG}/fresh"), 60);
    set_age(&live[0], SECS + 10);
    set_age(&live[2], SECS + 10);
    let dead = unit(&build, OLD, SECS + 10);
    let report = build.sweep(false);
    assert!(live[0].exists(), "каталог .fingerprint со свежим файлом");
    assert!(live[2].exists(), "каталог build со свежим файлом");
    assert_eq!(living(&dead), 0, "всё внутри давнее — удалено");
    // Файлы deps и examples живой единицы давние и удалены, остальное — два каталога живой единицы.
    assert_eq!(living(&[live[1].clone(), live[3].clone()]), 0);
    assert_eq!(report.removed, 6);
}
