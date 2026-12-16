//! Меры формы файлов: строки, байты, имена (`mod.rs`, части), тестовые модули и `pub mod` корня.
//! Они судят файл по его разбору и размеру, а не по токенам шаблона, поэтому судьи (`judge.rs`) у
//! них нет; какие файлы мера смотрит, решает охват правила (`reach.rs`).

use crate::measure::{MeasureBuf, MeasureOf};
use crate::scan::Analysis;

/// Мера нарушения и его описание, если файл `rel` нарушает меру формы. `bytes` — размер файла как
/// он лежит на диске; `analysis` — разбор файла; `test_path` — тестовый ли файл по пути с точки
/// зрения этого правила (встроенная классификация и его `tests`, `Reach::is_test_path`). `None` —
/// файл в порядке либо мера не меры формы.
pub(crate) fn violation(
    measure: &MeasureBuf,
    rel: &str,
    bytes: usize,
    analysis: &Analysis,
    test_path: bool,
) -> Option<(usize, String)> {
    let name = rel.rsplit('/').next().unwrap_or("");
    let a = analysis;
    let test = test_path || a.whole_file_test;
    match *measure {
        MeasureOf::FileLines { limit, test_limit } => {
            let (n, max, kind) = if test {
                (a.total, test_limit, "lines in a test file, test limit")
            } else {
                (a.production, limit, "production lines, limit")
            };
            (n > max).then(|| (n, format!("{n} {kind} {max}")))
        }
        // Файл целиком, без деления на production и тесты: размер нужен там, где важны байты.
        MeasureOf::FileBytes { limit } => {
            (bytes > limit).then(|| (bytes, format!("{bytes} bytes, limit {limit}")))
        }
        MeasureOf::NoModRs => (name == "mod.rs").then(|| (1, "mod.rs file".to_owned())),
        MeasureOf::NoPartFiles => {
            is_part_file(name).then(|| (1, "part file `part_<letter>.rs`".to_owned()))
        }
        MeasureOf::NoNumberedParts => {
            is_numbered_part(name).then(|| (1, "numbered part file `part_<digits>.rs`".to_owned()))
        }
        MeasureOf::TestLocality => {
            let n = a.inline_test_mods;
            (!test && n > 0).then(|| (n, format!("{n} inline test module(s) in a production file")))
        }
        MeasureOf::PubModCount { max } => {
            let root = rel == "src/lib.rs" || rel == "src/main.rs";
            let n = a.pub_mods;
            (root && n > max).then(|| (n, format!("{n} `pub mod` declarations, max {max}")))
        }
        MeasureOf::ForbiddenPattern { .. }
        | MeasureOf::MarkerNear { .. }
        | MeasureOf::RequiredAttr { .. }
        | MeasureOf::PatternInventory { .. }
        | MeasureOf::LintsInherited
        | MeasureOf::BannedEdges { .. }
        | MeasureOf::Acyclic { .. }
        | MeasureOf::BuildScripts { .. } => None,
    }
}

/// `part_<буква>.rs`: ровно одна буква между `part_` и `.rs`.
fn is_part_file(name: &str) -> bool {
    let Some(letter) = name
        .strip_prefix("part_")
        .and_then(|n| n.strip_suffix(".rs"))
    else {
        return false;
    };
    let mut chars = letter.chars();
    chars.next().is_some_and(char::is_alphabetic) && chars.next().is_none()
}

/// `part_<цифры>.rs`: одна или больше цифр ASCII между `part_` и `.rs`. Цифры других письменностей
/// и буквы вперемешку (`part_1a.rs`) номерной частью не считаются.
fn is_numbered_part(name: &str) -> bool {
    name.strip_prefix("part_")
        .and_then(|n| n.strip_suffix(".rs"))
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}
