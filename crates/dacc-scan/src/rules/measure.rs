//! Мера записи `rule!`: вариант `Measure` и его параметры-литералы становятся именем меры и
//! параметрами проекции (работа w-rule-forbidden-pattern).
//!
//! Схему мер — имена вариантов, ключи, типы — скан берёт у `dacc-rules`, откуда её берут разбор и
//! вывод проекции: новая мера не требует правки здесь, пока её параметры — числа, флаги, строки
//! и списки строк. Каждый параметр обязан быть литералом своего типа; всё остальное — отказ с
//! именем файла: проекция не может зависеть от значения, которое скан не видит. Готовая
//! проекция проверяется тем же разбором, что читает её макрос, поэтому негодный шаблон или
//! область останавливают сборку реестра, а не доживают до `cargo dacc emit rules`.

use dacc_rules::{MeasureBuf, MeasureSchema, Ty, Value};
use syn::{Expr, ExprLit, Ident, Lit, Member};

use super::{count, last_ident, number, parent_ident, tokens};
use crate::ScanError;

/// Имя и параметры меры в формате проекции из выражения `Measure::…`.
pub(super) fn measure_of(
    expr: &Expr,
    fail: &dyn Fn(String) -> ScanError,
) -> Result<(String, String), ScanError> {
    let (path, named): (&syn::Path, Vec<(&Member, &Expr)>) = match expr {
        Expr::Path(p) => (&p.path, Vec::new()),
        Expr::Struct(s) if s.rest.is_none() => (
            &s.path,
            s.fields.iter().map(|f| (&f.member, &f.expr)).collect(),
        ),
        other => {
            return Err(fail(format!(
                "measure must be a `Measure` variant, found `{}`",
                tokens(other)
            )))
        }
    };
    let variant = last_ident(path).map(Ident::to_string).unwrap_or_default();
    if parent_ident(path).is_none_or(|parent| parent != "Measure") {
        return Err(fail(format!(
            "measure must be written `Measure::<variant>`, found `{}`",
            tokens(path)
        )));
    }
    let Some(schema) = MeasureSchema::by_variant(&variant) else {
        return Err(fail(format!("unknown measure `{variant}`")));
    };
    let mut values: Vec<Option<Value>> = vec![None; schema.params.len()];
    for (member, expr) in named {
        let Member::Named(key) = member else {
            return Err(fail("measure parameters must be named".to_owned()));
        };
        let (cell, def) = values
            .iter_mut()
            .zip(schema.params.iter())
            .find(|(_, def)| key == def.name)
            .ok_or_else(|| fail(format!("unknown parameter `{key}` of `{variant}`")))?;
        if cell.is_some() {
            return Err(fail(format!("duplicate parameter `{key}`")));
        }
        *cell = Some(literal_of(def.ty, key, expr, fail)?);
    }
    let mut ordered = Vec::with_capacity(values.len());
    for (def, value) in schema.params.iter().zip(values) {
        ordered.push(value.ok_or_else(|| fail(format!("missing parameter `{}`", def.name)))?);
    }
    let params = schema.render(&ordered);
    MeasureBuf::parse(schema.kind, &params).map_err(fail)?;
    Ok((schema.kind.to_owned(), params))
}

/// Литерал параметра заданного типа.
fn literal_of(
    ty: Ty,
    key: &Ident,
    expr: &Expr,
    fail: &dyn Fn(String) -> ScanError,
) -> Result<Value, ScanError> {
    let what = format!("parameter `{key}`");
    match ty {
        Ty::Num => number(&what, expr, fail).map(Value::Num),
        Ty::Count => count(&what, expr, fail).map(Value::Num),
        Ty::Flag => match expr {
            Expr::Lit(ExprLit {
                lit: Lit::Bool(flag),
                ..
            }) => Ok(Value::Flag(flag.value)),
            other => Err(fail(format!(
                "{what} must be the literal `true` or `false`, found `{}`",
                tokens(other)
            ))),
        },
        Ty::Text => text_literal(&what, expr, fail).map(Value::Text),
        Ty::List => list_literal(&what, expr, fail).map(Value::List),
    }
}

/// Список строковых литералов `&[…]`; `what` называет параметр или поле записи в отказе.
pub(super) fn list_literal(
    what: &str,
    expr: &Expr,
    fail: &dyn Fn(String) -> ScanError,
) -> Result<Vec<String>, ScanError> {
    let list = match expr {
        Expr::Reference(r) => &*r.expr,
        other => other,
    };
    let Expr::Array(array) = list else {
        return Err(fail(format!(
            "{what} must be a literal list `&[…]` of string literals, found `{}`",
            tokens(expr)
        )));
    };
    let mut items = Vec::new();
    for element in &array.elems {
        items.push(text_literal(
            &format!("an element of {what}"),
            element,
            fail,
        )?);
    }
    Ok(items)
}

/// Значение строкового литерала (обычного или сырого).
fn text_literal(
    what: &str,
    expr: &Expr,
    fail: &dyn Fn(String) -> ScanError,
) -> Result<String, ScanError> {
    match expr {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Ok(text.value()),
        other => Err(fail(format!(
            "{what} must be a string literal, found `{}`",
            tokens(other)
        ))),
    }
}
