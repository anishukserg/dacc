//! Проверки `work new` до записи файла (работа w-trial-refusals, находки пробного перевода пилота B):
//! запись, которая не соберёт реестр, не пишется. Три вида отказа: недостающие обязательные флаги
//! называются разом, работа Toil выше Local отказывается сразу, работа в закрытом срезе
//! отказывается по свёртке журнала — той же, что у `work state`.

use crate::code;
use crate::work::{refused, usage, Refusal};
use crate::work_context::Context;

/// Радиусы, как их называет флаг `--radius`.
const RADII: &str = "local|crate|contract|persistent|irreversible";

/// Происхождения, как их называет флаг `--origin`.
const ORIGINS: &str =
    "decision|specification|divergence|defect|request|inquiry|retirement|obligation|toil";

/// Обязательные флаги общей части и происхождения, в порядке использования; `present` отвечает,
/// назван ли флаг (по первому слову: `--slice`, `--title`, …). Идентификатор работы — не флаг, он
/// в списке первым словом «a work id». Флаги происхождения известны, только когда `--origin`
/// назван и опознан; чужое значение отвергает разбор происхождения следом.
pub(crate) fn missing_flags(
    id_given: bool,
    origin: Option<&str>,
    present: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut missing = Vec::new();
    if !id_given {
        missing.push("a work id <w-slug>".to_owned());
    }
    for spec in [
        "--slice <s-slug>".to_owned(),
        "--title <text>".to_owned(),
        "--outcome <text>".to_owned(),
        "--taxon <Subsystem>".to_owned(),
        format!("--radius <{RADII}>"),
        format!("--origin <{ORIGINS}>"),
    ] {
        if !present(first_word(&spec)) {
            missing.push(spec);
        }
    }
    // Без `--origin` флаги происхождения неизвестны, и список их не называет.
    for spec in origin.map_or(&[][..], origin_flags) {
        if !present(first_word(spec)) {
            missing.push((*spec).to_owned());
        }
    }
    missing
}

/// Отказ о недостающих флагах: все названы одним текстом.
pub(crate) fn missing_refusal(missing: &[String]) -> Refusal {
    usage(
        code::USAGE,
        format!(
            "work new needs these flags, which are missing: {}",
            missing.join(", ")
        ),
    )
}

/// Обязательные флаги происхождения; чужое имя — пусто.
fn origin_flags(origin: &str) -> &'static [&'static str] {
    match origin {
        "decision" => &["--adr <adr-slug>"],
        "specification" => &["--rfc <rfc-slug>"],
        "obligation" => &["--obligation <o-slug>"],
        "divergence" => &["--rfc <rfc-slug>", "--limitation <l-slug>"],
        "defect" => &["--rfc <rfc-slug>", "--violated <text>"],
        "inquiry" => &[
            "--question <text>",
            "--produces <Adr|Rfc|Measurement>",
            "--timebox <days>",
        ],
        "retirement" => &["--superseded <adr-slug>"],
        "request" => &["--intake <i-slug>"],
        "toil" => &["--justification <text>"],
        _ => &[],
    }
}

fn first_word(spec: &str) -> &str {
    spec.split_whitespace().next().unwrap_or(spec)
}

/// Радиус без учёта регистра в имя варианта `BlastRadius`: `local`, `Local` и `LOCAL` — `Local`.
pub(crate) fn normalize_radius(value: &str) -> Result<String, Refusal> {
    match value.to_ascii_lowercase().as_str() {
        "local" => Ok("Local".to_owned()),
        "crate" => Ok("Crate".to_owned()),
        "contract" => Ok("Contract".to_owned()),
        "persistent" => Ok("Persistent".to_owned()),
        "irreversible" => Ok("Irreversible".to_owned()),
        _ => Err(usage(
            code::USAGE,
            format!("--radius is local, crate, contract, persistent or irreversible, not {value}"),
        )),
    }
}

/// Работа Toil не выше Local: выше реестр не соберётся (утверждение скана), а запись уже лежала бы
/// в дереве. `radius` — имя варианта после [`normalize_radius`].
pub(crate) fn ensure_toil_within_local(origin: Option<&str>, radius: &str) -> Result<(), Refusal> {
    if origin == Some("toil") && radius != "Local" {
        return Err(usage(
            code::TOIL_ABOVE_LOCAL,
            "--origin toil takes --radius local: a Toil work cannot declare a radius above Local, and the registry does not build with one",
        ));
    }
    Ok(())
}

/// Закрытый срез новой работы не принимает: реестр не соберётся («slice … is closed by event …,
/// but work … is not finished»), а `commit` и `status` этого не заметили бы. Состояние среза
/// читает свёртка журнала, как `work state`.
pub(crate) fn ensure_slice_open(context: &Context, slice: &str) -> Result<(), Refusal> {
    let slug = slice.replace('_', "-");
    match context.journal.closed_slices.get(&slug) {
        Some(event) => Err(refused(
            code::WORK_IN_CLOSED_SLICE,
            format!("slice {slug} is closed by event {event}: a closed slice takes no new work"),
        )),
        None => Ok(()),
    }
}
