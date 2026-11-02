//! Замороженный образец реестра (ADR-2026-076, работа w-records-frozen-form):
//! каталог `examples/frozen-registry`, обход его файлов и хэш их содержимого.
//!
//! Хэш — свой FNV-1a на 64 бита: `DefaultHasher` из стандартной библиотеки
//! между версиями Rust не стабилен, а заморозка обязана держаться на любом
//! тулчейне. В хэш входят относительные пути и содержимое файлов в порядке
//! путей, поэтому добавленный, удалённый и переименованный файл меняют его так
//! же, как правка содержимого.

use std::fs;
use std::path::{Path, PathBuf};

/// Каталог образца в дереве DACC.
pub fn sample_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/frozen-registry")
}

/// Файлы каталога: пути от каталога, по порядку путей. Каталог сборки `target`
/// образцу не принадлежит.
pub fn files(dir: &Path) -> Vec<PathBuf> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
            .map(|entry| entry.expect("запись каталога").path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                if path.file_name().is_some_and(|name| name != "target") {
                    walk(base, &path, out);
                }
            } else {
                out.push(
                    path.strip_prefix(base)
                        .expect("путь от каталога")
                        .to_owned(),
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out
}

/// Шаг FNV-1a: исключающее или со знаком, затем умножение на простое.
fn fnv1a(state: u64, bytes: &[u8]) -> u64 {
    bytes.iter().fold(state, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// FNV-1a на 64 бита от байтов.
pub fn fnv1a_64(bytes: &[u8]) -> u64 {
    fnv1a(0xcbf2_9ce4_8422_2325, bytes)
}

/// Файлы, которые порождает инструмент, а не автор образца: проекция
/// `dacc.allow` перепорождается командой `emit rules` у каждого члена
/// рабочего пространства, и смена её заголовка в выпуске 1.x — не правка
/// образца. В хэш они не входят.
const GENERATED: [&str; 1] = ["dacc.allow"];

/// Хэш каталога: для каждого файла путь, нулевой байт, содержимое и байт
/// `0xff`; порядок — порядок путей, порождённые файлы пропущены.
pub fn directory_hash(dir: &Path) -> u64 {
    files(dir)
        .iter()
        .filter(|path| !GENERATED.iter().any(|name| path.as_os_str() == *name))
        .fold(0xcbf2_9ce4_8422_2325, |state, path| {
            let content = fs::read(dir.join(path)).expect("файл образца");
            let state = fnv1a(state, path.to_string_lossy().as_bytes());
            let state = fnv1a(state, &[0]);
            let state = fnv1a(state, &content);
            fnv1a(state, &[0xff])
        })
}

/// Сверка каталога с записанным хэшем: `Ok`, если совпал, иначе текст отказа с
/// текущим хэшем и правилом. Сверка вынесена из теста, чтобы её самоё можно было
/// проверить на испорченной копии: сверка, которая всегда отвечает `Ok`, иначе
/// держала бы заморозку одним видом.
pub fn verify(dir: &Path, expected: u64) -> Result<(), String> {
    let hash = directory_hash(dir);
    if hash == expected {
        return Ok(());
    }
    Err(format!(
        "образец реестра {} изменён: текущий хэш {hash:#018x}, записан {expected:#018x}, файлов \
         {}. Образец держит записи в форме 1.1 и меняется только решением со сменой major; до \
         выпуска 1.1.0 его можно обновлять отдельным коммитом, в сообщении которого названа \
         причина. Новый файл для нового вида записи допустим и меняет хэш осознанно: запишите \
         новую константу FROZEN_HASH в crates/dacc-cli/tests/frozen_registry.rs тем же коммитом. \
         Правка образца ради того, чтобы он снова собрался после изменения DACC, — нарушение \
         обещания: запись в форме 1.1 обязана собираться без правок.",
        dir.display(),
        files(dir).len()
    ))
}

/// Копия образца в `to`: каталоги создаются, файлы переписываются байтами.
pub fn copy_sample(to: &Path) {
    let from = sample_dir();
    for path in files(&from) {
        let target = to.join(&path);
        fs::create_dir_all(target.parent().expect("у файла есть каталог")).expect("каталог копии");
        fs::copy(from.join(&path), target).expect("файл образца скопирован");
    }
}
