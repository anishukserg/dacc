//! Заморозка образца реестра (ADR-2026-076, работа w-records-frozen-form):
//! файлы `examples/frozen-registry` — записи всех видов в форме 1.1, журнал,
//! таксономия и крейт реестра — не меняются в пределах major. Хэш их
//! содержимого записан здесь константой; тест краснеет на любой правке,
//! добавлении, удалении и переименовании файла.
//!
//! Что тест не доказывает: что образец собирается. Это делает калитка: образец
//! — член рабочего пространства, и его собирает каждый прогон. Тест держит
//! другое: образец не подправили под новый выпуск вместо того, чтобы сохранить
//! форму записей.

mod common;

use common::frozen::{copy_sample, directory_hash, fnv1a_64, sample_dir, verify};
use std::fs;

/// Хэш замороженного образца. Менять константу — значит менять образец.
const FROZEN_HASH: u64 = 0x0f72_9553_f743_c922;

/// Образец не изменился. Отказ называет текущий хэш, число файлов и правило.
#[test]
fn the_frozen_sample_is_unchanged() {
    if let Err(message) = verify(&sample_dir(), FROZEN_HASH) {
        panic!("{message}");
    }
}

/// Хэш — настоящий FNV-1a на 64 бита: известные значения алгоритма.
#[test]
fn the_hash_is_fnv_1a_64() {
    assert_eq!(fnv1a_64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a_64(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a_64(b"foobar"), 0x8594_4171_f739_67e8);
}

/// Сверка живая: копия образца проходит её, а правка байта, добавленный,
/// удалённый и переименованный файл — нет. Тест держит саму сверку: она не
/// отвечает `Ok` всегда и не сверяет каталог с его же хэшем.
#[test]
fn the_check_sees_content_added_removed_and_renamed_files() {
    let case = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("dacc-cli")
        .join(format!("frozen-hash-{}", std::process::id()));
    let _ = fs::remove_dir_all(&case);
    copy_sample(&case);
    assert_eq!(directory_hash(&case), directory_hash(&sample_dir()));
    assert_eq!(verify(&case, FROZEN_HASH), Ok(()), "копия образца");

    let record = case.join("limitation/l-frozen.rs");
    let text = fs::read_to_string(&record).expect("запись образца");
    fs::write(&record, text.replacen("Ограничение", "Ограничения", 1)).expect("правка");
    assert!(verify(&case, FROZEN_HASH).is_err(), "правка содержимого");
    fs::write(&record, &text).expect("возврат");
    assert_eq!(verify(&case, FROZEN_HASH), Ok(()), "возврат правки");

    fs::write(case.join("extra.rs"), "//! Лишний файл.\n").expect("лишний файл");
    assert!(verify(&case, FROZEN_HASH).is_err(), "добавленный файл");
    fs::remove_file(case.join("extra.rs")).expect("уборка");

    fs::remove_file(&record).expect("удаление");
    assert!(verify(&case, FROZEN_HASH).is_err(), "удалённый файл");
    fs::write(&record, &text).expect("возврат");

    fs::rename(&record, case.join("limitation/l-frozen-renamed.rs")).expect("переименование");
    assert!(verify(&case, FROZEN_HASH).is_err(), "переименованный файл");
    let _ = fs::remove_dir_all(&case);
}
