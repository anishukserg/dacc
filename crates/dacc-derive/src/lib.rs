//! A marker attribute for code anchors.
//!
//! **Returns the annotated item without any change.** All the work happens in a
//! separate source scan (`dacc-scan`) that reads the file text and generates the
//! reference constants.
//!
//! This matters. The previous scheme registered anchors through `inventory`, so
//! the attribute generated an extra top-level item — which made it impossible to
//! anchor methods inside an `impl` and to check references from `build.rs`. A
//! marker that generates nothing is free of both limits.
//!
//! The attribute does one thing — it checks its arguments by the same rules as
//! the scan (`dacc_core::anchor_rules`). Otherwise a typo in a key would silently
//! drop the anchor, and an unknown mode would silently become `ref`. Parsing is
//! written on `proc_macro` without `syn`: the attribute lives in product code,
//! and its build must not pull in a parser.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]

// Правила о форме дерева проверяются при сборке крейта (решение 60, работа w-file-size-rule).
dacc_rules_macro::check_crate!();

use dacc_core::anchor_rules::{check_anchor_mode, check_slug_id};
use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

/// Помечает фрагмент кода идентификатором, на который могут ссылаться решения.
///
/// ```
/// #[dacc_derive::doc_anchor(id = "plan-ir", mode = "snippet")]
/// pub struct PlanIr { pub steps: Vec<u32> }
/// ```
///
/// Режим отображения (`ref` | `embed` | `snippet`) принадлежит владельцу кода,
/// а не автору решения: он определяет, вставлять ли текст фрагмента в рендер.
///
/// Аргументы проверяются здесь же, на месте разметки. Опечатка в ключе не
/// убирает разметку молча (атака E4). У `compile_error!` макроса нет кода ошибки,
/// и атаки ниже проходят на любой ошибке компиляции; точный текст отказа
/// доказывает `tests/attack_messages.rs`:
///
/// ```compile_fail
/// #[dacc_derive::doc_anchor(idd = "plan-ir")]
/// pub struct PlanIr;
/// ```
///
/// Неизвестный режим не становится молча `ref`:
///
/// ```compile_fail
/// #[dacc_derive::doc_anchor(id = "plan-ir", mode = "snipet")]
/// pub struct PlanIr;
/// ```
///
/// Идентификатор обязан отображаться в имя константы:
///
/// ```compile_fail
/// #[dacc_derive::doc_anchor(id = "type")]
/// pub struct PlanIr;
/// ```
#[proc_macro_attribute]
pub fn doc_anchor(args: TokenStream, item: TokenStream) -> TokenStream {
    match check_args(args) {
        Ok(()) => item,
        Err((span, message)) => {
            // Элемент возвращается рядом с ошибкой, чтобы за ней не шла
            // лавина вторичных ошибок «элемент не найден».
            let mut out = compile_error(span, &message);
            out.extend(item);
            out
        }
    }
}

/// Помечает фрагмент кода решением, которое им управляет (решение 56): код
/// называет решение строкой `adr-ГГГГ-ННН`.
///
/// ```
/// #[dacc_derive::governed_by("adr-2026-056")]
/// pub fn step() {}
/// ```
///
/// Атрибут возвращает элемент без изменений и проверяет только форму слага.
/// Существование решения и его статус — не здесь: продуктовый крейт не знает
/// реестра, их сверяет скан реестра при сборке крейта документов. Тот же слаг,
/// записанный с опечаткой в форме, отвергается на месте; точный текст отказа
/// доказывает `tests/attack_messages.rs`.
#[proc_macro_attribute]
pub fn governed_by(args: TokenStream, item: TokenStream) -> TokenStream {
    match check_governed(args) {
        Ok(()) => item,
        Err((span, message)) => {
            let mut out = compile_error(span, &message);
            out.extend(item);
            out
        }
    }
}

/// Отказ: место ошибки и текст.
type Rejection = (Span, String);

/// Разбирает единственный аргумент: строку-слаг решения.
fn check_governed(args: TokenStream) -> Result<(), Rejection> {
    let mut tokens = args.into_iter();
    let Some(first) = tokens.next() else {
        return Err((
            Span::call_site(),
            "governed_by needs the decision slug, for example governed_by(\"adr-2026-001\")"
                .to_owned(),
        ));
    };
    let not_a_string = || {
        (
            first.span(),
            "governed_by expects the decision slug as a double-quoted string without escapes"
                .to_owned(),
        )
    };
    let TokenTree::Literal(lit) = &first else {
        return Err(not_a_string());
    };
    let slug = string_value(lit).ok_or_else(not_a_string)?;
    // Висячая запятая допустима; второй аргумент — нет.
    let rest: Vec<TokenTree> = tokens.collect();
    let extra = match rest.as_slice() {
        [] => None,
        [TokenTree::Punct(p)] if p.as_char() == ',' => None,
        [extra, ..] => Some(extra),
    };
    if let Some(extra) = extra {
        return Err((
            extra.span(),
            "governed_by takes exactly one decision slug".to_owned(),
        ));
    }
    check_decision_slug(&slug).map_err(|message| (lit.span(), message))
}

/// Форма слага решения: `adr-` и год из четырёх цифр, номер из трёх.
fn check_decision_slug(slug: &str) -> Result<(), String> {
    let digits =
        |part: &str, len: usize| part.len() == len && part.bytes().all(|b| b.is_ascii_digit());
    let well_formed = slug
        .strip_prefix("adr-")
        .and_then(|rest| rest.split_once('-'))
        .is_some_and(|(year, number)| digits(year, 4) && digits(number, 3));
    if well_formed {
        Ok(())
    } else {
        Err(format!(
            "decision slug {slug:?} must look like adr-YYYY-NNN: four digits of the year, three of the number"
        ))
    }
}

/// Разбирает `id = "…"` и необязательный `mode = "…"`.
fn check_args(args: TokenStream) -> Result<(), Rejection> {
    let mut tokens = args.into_iter();
    let mut id: Option<(String, Span)> = None;
    let mut mode: Option<(String, Span)> = None;
    let mut last_key = Span::call_site();

    while let Some(tree) = tokens.next() {
        let key = match tree {
            TokenTree::Ident(key) => key,
            other @ (TokenTree::Group(_) | TokenTree::Punct(_) | TokenTree::Literal(_)) => {
                return Err((other.span(), "expected the key id or mode".to_owned()))
            }
        };
        last_key = key.span();
        match tokens.next() {
            Some(TokenTree::Punct(p)) if p.as_char() == '=' => {}
            other => {
                return Err((
                    span_or(other, key.span()),
                    format!("expected `=` after the key {key}"),
                ))
            }
        }
        let value = match tokens.next() {
            Some(TokenTree::Literal(lit)) => match string_value(&lit) {
                Some(text) => (text, lit.span()),
                None => {
                    return Err((
                        lit.span(),
                        "expected a double-quoted string without escapes".to_owned(),
                    ))
                }
            },
            other => {
                return Err((
                    span_or(other, key.span()),
                    format!("expected a string after `{key} =`"),
                ))
            }
        };
        let slot = match key.to_string().as_str() {
            "id" => &mut id,
            "mode" => &mut mode,
            other => {
                return Err((
                    key.span(),
                    format!("unknown anchor key {other:?}; allowed are id and mode"),
                ))
            }
        };
        if slot.replace(value).is_some() {
            return Err((key.span(), format!("key {key} is given twice")));
        }
        match tokens.next() {
            None => break,
            Some(TokenTree::Punct(p)) if p.as_char() == ',' => {}
            Some(other) => {
                return Err((
                    other.span(),
                    "expected a comma between arguments".to_owned(),
                ))
            }
        }
    }

    let (id, id_span) = id.ok_or_else(|| (last_key, "the anchor has no id".to_owned()))?;
    check_slug_id(&id).map_err(|e| (id_span, e))?;
    if let Some((mode, mode_span)) = mode {
        check_anchor_mode(&mode).map_err(|e| (mode_span, e))?;
    }
    Ok(())
}

fn span_or(tree: Option<TokenTree>, fallback: Span) -> Span {
    tree.map_or(fallback, |t| t.span())
}

/// Значение обычного строкового литерала без экранирования.
fn string_value(lit: &Literal) -> Option<String> {
    let text = lit.to_string();
    let inner = text.strip_prefix('"')?.strip_suffix('"')?;
    (!inner.contains('\\')).then(|| inner.to_owned())
}

/// `::core::compile_error!("…");` с местом, указывающим на ошибочный аргумент.
fn compile_error(span: Span, message: &str) -> TokenStream {
    let mut text = Literal::string(message);
    text.set_span(span);
    let mut args = Group::new(
        Delimiter::Parenthesis,
        TokenStream::from(TokenTree::Literal(text)),
    );
    args.set_span(span);
    [
        punct(':', Spacing::Joint, span),
        punct(':', Spacing::Alone, span),
        TokenTree::Ident(Ident::new("core", span)),
        punct(':', Spacing::Joint, span),
        punct(':', Spacing::Alone, span),
        TokenTree::Ident(Ident::new("compile_error", span)),
        punct('!', Spacing::Alone, span),
        TokenTree::Group(args),
        punct(';', Spacing::Alone, span),
    ]
    .into_iter()
    .collect()
}

fn punct(ch: char, spacing: Spacing, span: Span) -> TokenTree {
    let mut p = Punct::new(ch, spacing);
    p.set_span(span);
    TokenTree::Punct(p)
}
