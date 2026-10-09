//! Сверка идентификатора-литерала записи с именем её файла.
//!
//! Запись слоя работы и слоя знания принимает свой идентификатор первым
//! аргументом макроса (`work!("w-a", …)`), а типизированная ссылка строится из
//! имени файла. Если они расходятся, правила, сравнивающие `WorkItem.id` со
//! ссылками, молча не находят запись. Скан разбирает файл и так — здесь он
//! заодно сверяет литерал с именем.

use crate::ScanError;

/// Идентификатор, объявленный первым аргументом вызова макроса `macro_name`.
fn declared_id(text: &str, macro_name: &str, file: &str) -> Result<String, ScanError> {
    let parse_error = |detail: String| ScanError::Parse {
        file: file.into(),
        detail,
    };
    let ast = syn::parse_file(text).map_err(|e| parse_error(e.to_string()))?;
    let mac = ast
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Macro(m)
                if m.mac
                    .path
                    .segments
                    .last()
                    .is_some_and(|s| s.ident == macro_name) =>
            {
                Some(&m.mac)
            }
            _ => None,
        })
        .ok_or_else(|| parse_error(format!("no {macro_name}! call found")))?;
    let first = mac
        .tokens
        .clone()
        .into_iter()
        .next()
        .ok_or_else(|| parse_error(format!("{macro_name}! has no identifier argument")))?;
    syn::parse2::<syn::LitStr>(first.into())
        .map(|lit| lit.value())
        .map_err(|_| {
            parse_error(format!(
                "the first argument of {macro_name}! must be the identifier string literal"
            ))
        })
}

/// Литерал первого аргумента обязан совпасть с именем файла `stem`.
pub(crate) fn check_record_id(
    text: &str,
    macro_name: &str,
    stem: &str,
    file: &str,
) -> Result<(), ScanError> {
    let declared = declared_id(text, macro_name, file)?;
    if declared == stem {
        return Ok(());
    }
    Err(ScanError::IdMismatch {
        file: file.to_owned(),
        declared,
        expected: stem.to_owned(),
    })
}
