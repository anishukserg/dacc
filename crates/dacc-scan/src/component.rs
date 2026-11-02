//! Скан записей component! и проверка полноты покрытия (решение 56, работа
//! w-component-record): каждый член снимка `workspace.tsv` принадлежит ровно
//! одной записи.
//!
//! Полноту судит скан, потому что компилятор видит только то, что записано:
//! отсутствие записи ему не видно. Обратная сторона — запись на исчезнувшего
//! члена — на совести компилятора: член в записи указан путём к константе
//! модуля `workspace`, и константа без члена не резолвится.
//!
//! Нет файла `workspace.tsv` — полнота не проверяется: сверять не с чем, а
//! снимок без команды `emit workspace` наблюдателя не имеет. Нет каталога
//! `component` — он пуст: реестры без записей компонентов остаются валидными,
//! пока у них нет снимка.

use std::{fs, path::Path};

use proc_macro2::TokenTree;

use crate::{plan, workspace, ScanError, ScannedSlug};

/// Каталог записей компонентов в каталоге реестра.
pub(crate) const DIR: &str = "component";

/// Сканирует каталог записей и, при наличии снимка рабочего пространства,
/// сверяет с ним покрытие.
pub(crate) fn scan(registry_dir: &Path) -> Result<Vec<ScannedSlug>, ScanError> {
    let dir = registry_dir.join(DIR);
    let records = if dir.is_dir() {
        plan::scan_plan(&dir, &plan::COMPONENTS)?
    } else {
        Vec::new()
    };
    if let Some((file, members)) = workspace::read(registry_dir)? {
        let named = records
            .iter()
            .map(|record| Ok((record, member_of(record)?)))
            .collect::<Result<Vec<_>, ScanError>>()?;
        check_coverage(&members, &named, &file)?;
    }
    Ok(records)
}

/// Член каждой записи — последний сегмент пути в поле `member:`; он совпадает
/// с константой модуля `workspace` (имя пакета без дефисов).
fn member_of(record: &ScannedSlug) -> Result<String, ScanError> {
    let text =
        fs::read_to_string(&record.file).map_err(|error| ScanError::Io(error.to_string()))?;
    let parsed =
        syn::parse_file(&text).map_err(|error| ScanError::syntax(&record.file, &text, &error))?;
    for item in &parsed.items {
        let syn::Item::Macro(call) = item else {
            continue;
        };
        if call
            .mac
            .path
            .segments
            .last()
            .is_none_or(|s| s.ident != "component")
        {
            continue;
        }
        if let Some(ident) = member_field(call.mac.tokens.clone()) {
            return Ok(ident);
        }
    }
    Err(ScanError::parse(
        &record.file,
        "component! has no `member:` field naming a workspace member",
    ))
}

/// Последний идентификатор значения поля `member:` на верхнем уровне вызова.
fn member_field(tokens: proc_macro2::TokenStream) -> Option<String> {
    let mut iter = tokens.into_iter().peekable();
    while let Some(token) = iter.next() {
        let is_member = matches!(&token, TokenTree::Ident(ident) if ident == "member");
        let colon = matches!(iter.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':');
        if !(is_member && colon) {
            continue;
        }
        iter.next();
        let mut last = None;
        for value in iter.by_ref() {
            match value {
                TokenTree::Punct(p) if matches!(p.as_char(), ',' | ';') => break,
                TokenTree::Ident(ident) => last = Some(ident.to_string()),
                _ => {}
            }
        }
        return last;
    }
    None
}

/// Каждый член снимка покрыт ровно одной записью.
fn check_coverage(
    members: &[workspace::Member],
    records: &[(&ScannedSlug, String)],
    snapshot: &str,
) -> Result<(), ScanError> {
    for member in members {
        let ident = member.name.replace('-', "_");
        let covering: Vec<&str> = records
            .iter()
            .filter(|(_, named)| *named == ident)
            .map(|(record, _)| record.slug.as_str())
            .collect();
        let detail = match covering.as_slice() {
            [_] => continue,
            [] => format!("member {} has no component! record", member.name),
            many => format!(
                "member {} has more than one component! record ({})",
                member.name,
                many.join(", ")
            ),
        };
        return Err(ScanError::Coverage {
            file: snapshot.to_owned(),
            detail,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_member_is_the_last_segment_of_the_path() {
        let tokens: proc_macro2::TokenStream =
            "\"c-x\", member: crate::workspace::dacc_cli, owner: a::b"
                .parse()
                .unwrap();
        assert_eq!(member_field(tokens).as_deref(), Some("dacc_cli"));
        let none: proc_macro2::TokenStream = "\"c-x\", owner: member".parse().unwrap();
        assert_eq!(member_field(none), None);
    }

    /// Значение поля кончается на `;` секции необязательных полей (ADR-2026-076):
    /// идентификаторы за `;` членом не становятся.
    #[test]
    fn the_member_value_ends_at_a_semicolon() {
        let tokens: proc_macro2::TokenStream =
            "\"c-x\", owner: a::b, member: crate::workspace::dacc_cli; later: crate::x::y"
                .parse()
                .unwrap();
        assert_eq!(member_field(tokens).as_deref(), Some("dacc_cli"));
    }
}
