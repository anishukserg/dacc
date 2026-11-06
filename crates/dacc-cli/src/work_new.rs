//! Генератор `work new` (решение 5): пишет файл единицы работы по аргументам,
//! а по первым десяти единицам записывает замер трения — время заведения и
//! число циклов сборки.

use crate::code::{self, Code};
use crate::format::Format;
use crate::work_new_checks as checks;
use crate::work_new_form::{self, Form};
use std::fs;
use std::io::Write;
use std::path::Path;

/// Аргументы `work new`, разобранные в поля схемы единицы работы.
struct WorkSpec {
    id: String,
    slice: String,
    title: String,
    outcome: String,
    /// Имя подсистемы, как в таксономии: `Cli`, `Work`, …
    taxon: String,
    /// Имя радиуса: `Local`, `Crate`, …
    radius: String,
    origin: Origin,
    /// Число циклов сборки до первой успешной (по умолчанию один).
    cycles: u32,
}

/// Происхождение единицы работы — один вариант `WorkOrigin`.
enum Origin {
    Decision(String),
    Specification(String),
    Divergence {
        rfc: String,
        limitation: String,
    },
    /// Дефект без записи ограничения (решение 63): спецификация и текст
    /// нарушенного обещания.
    Defect {
        rfc: String,
        violated: String,
    },
    Inquiry {
        question: String,
        produces: String,
        timebox: u16,
    },
    Retirement(String),
    Obligation(String),
    /// Работа из входящей заявки (решение 65): slug записи `intake!`.
    Request(String),
    Toil(String),
}

/// Дополнительные аргументы происхождения, общие для всех вариантов.
struct OriginArgs {
    adr: Option<String>,
    rfc: Option<String>,
    limitation: Option<String>,
    obligation: Option<String>,
    question: Option<String>,
    produces: Option<String>,
    timebox: Option<String>,
    superseded: Option<String>,
    justification: Option<String>,
    violated: Option<String>,
    intake: Option<String>,
}

impl OriginArgs {
    /// Флаг происхождения назван; пустой текст `--violated` не назван.
    fn given(&self, flag: &str) -> bool {
        let named = |value: &Option<String>| value.is_some();
        match flag {
            "--adr" => named(&self.adr),
            "--rfc" => named(&self.rfc),
            "--limitation" => named(&self.limitation),
            "--obligation" => named(&self.obligation),
            "--question" => named(&self.question),
            "--produces" => named(&self.produces),
            "--timebox" => named(&self.timebox),
            "--superseded" => named(&self.superseded),
            "--justification" => named(&self.justification),
            "--violated" => self
                .violated
                .as_deref()
                .is_some_and(|text| !text.trim().is_empty()),
            "--intake" => named(&self.intake),
            _ => false,
        }
    }
}

/// `cargo dacc work new <w-slug> --slice <s-slug> --title … --outcome …
/// --taxon … --radius … --origin …`.
pub fn work_new(words: &[String], format: Format) -> Result<u8, crate::work::Refusal> {
    // xml поддержан map и where — как в слое доступа (работа w-machine-refusals).
    if format == Format::Xml {
        return Err(usage(
            code::FORMAT_CHOICE,
            "xml is supported by map and where",
        ));
    }
    let mut spec = WorkSpec::parse(words)?;
    let context = crate::work::Context::open()?;
    spec.taxon = resolve_taxon(&context.repo, &spec.taxon)?;
    crate::work::ensure_no_drift(&context.repo)?;
    checks::ensure_slice_open(&context, &spec.slice)?;
    let path = context
        .repo
        .root
        .join(context.repo.config.work_dir())
        .join(format!("{}.rs", spec.id));
    if path.exists() {
        return Err(refused(
            code::USAGE,
            format!("{} already exists: {}", spec.id, path.display()),
        ));
    }
    let text = spec.render(Form::read(&context.repo.root, &context.repo.config));
    fs::write(&path, text).map_err(|error| {
        usage(
            code::EVENT_NOT_WRITTEN,
            format!("{} not written: {error}", path.display()),
        )
    })?;
    // Замер пишется после файла работы; при отказе замера файл работы
    // откатывается — единица работы не остаётся в дереве наполовину.
    if let Err(problem) = record_measurement(
        &context.repo.root,
        &context.repo.config.doc,
        &spec.id,
        spec.cycles,
    ) {
        let _ = fs::remove_file(&path);
        return Err(problem);
    }
    let note = match &spec.origin {
        Origin::Divergence { rfc, limitation } => {
            Some(work_new_form::divergence_note(rfc, limitation))
        }
        _ => None,
    };
    work_new_form::answer(&spec.id, &path, note.as_deref(), format);
    Ok(0)
}

/// Замер трения (решение 5): одна строка на единицу — время, slug, циклы сборки.
/// Пишется в `<doc>/work-new.tsv`, где `<doc>` — корень реестра из настройки:
/// замер живёт рядом с единицами работы, а не в захардкоженном каталоге.
fn record_measurement(
    root: &Path,
    doc: &str,
    id: &str,
    cycles: u32,
) -> Result<(), crate::work::Refusal> {
    let path = root.join(doc).join("work-new.tsv");
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|error| {
            usage(
                code::EVENT_NOT_WRITTEN,
                format!("{} not created: {error}", dir.display()),
            )
        })?;
    }
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|error| {
            usage(
                code::EVENT_NOT_WRITTEN,
                format!("{} not opened: {error}", path.display()),
            )
        })?;
    writeln!(file, "{}\t{id}\t{cycles}", dacc_journal::time::now()).map_err(|error| {
        usage(
            code::EVENT_NOT_WRITTEN,
            format!("{} not written: {error}", path.display()),
        )
    })?;
    Ok(())
}

fn refused(code: Code, reason: impl Into<String>) -> crate::work::Refusal {
    crate::work::refused(code, reason)
}

fn usage(code: Code, reason: impl Into<String>) -> crate::work::Refusal {
    crate::work::usage(code, reason)
}

impl WorkSpec {
    fn parse(words: &[String]) -> Result<WorkSpec, crate::work::Refusal> {
        let mut id = None;
        let mut slice = None;
        let mut title = None;
        let mut outcome = None;
        let mut taxon = None;
        let mut radius = None;
        let mut origin_type = None;
        let mut adr = None;
        let mut rfc = None;
        let mut limitation = None;
        let mut obligation = None;
        let mut question = None;
        let mut produces = None;
        let mut timebox = None;
        let mut superseded = None;
        let mut justification = None;
        let mut violated = None;
        let mut intake = None;
        let mut cycles = 1u32;

        let mut iter = words.iter();
        while let Some(word) = iter.next() {
            let mut value = |name: &str| {
                iter.next()
                    .ok_or_else(|| usage(code::FLAG_NEEDS_VALUE, format!("{name} needs a value")))
            };
            match word.as_str() {
                "--slice" => slice = Some(value("--slice")?.clone()),
                "--title" => title = Some(value("--title")?.clone()),
                "--outcome" => outcome = Some(value("--outcome")?.clone()),
                "--taxon" => taxon = Some(value("--taxon")?.clone()),
                "--radius" => radius = Some(value("--radius")?.clone()),
                "--origin" => origin_type = Some(value("--origin")?.clone()),
                "--adr" => adr = Some(value("--adr")?.clone()),
                "--rfc" => rfc = Some(value("--rfc")?.clone()),
                "--limitation" => limitation = Some(value("--limitation")?.clone()),
                "--obligation" => obligation = Some(value("--obligation")?.clone()),
                "--question" => question = Some(value("--question")?.clone()),
                "--produces" => produces = Some(value("--produces")?.clone()),
                "--timebox" => timebox = Some(value("--timebox")?.clone()),
                "--superseded" => superseded = Some(value("--superseded")?.clone()),
                "--justification" => justification = Some(value("--justification")?.clone()),
                "--violated" => violated = Some(value("--violated")?.clone()),
                "--intake" => intake = Some(value("--intake")?.clone()),
                "--cycles" => {
                    let raw = value("--cycles")?;
                    cycles = raw
                        .parse::<u32>()
                        .map_err(|_| usage(code::USAGE, "--cycles needs a number"))?;
                }
                flag if flag.starts_with("--") => {
                    return Err(usage(
                        code::UNKNOWN_ARGUMENT,
                        format!("unknown argument {flag}"),
                    ))
                }
                _ if id.is_none() => id = Some(word.clone()),
                _ => {
                    return Err(usage(
                        code::UNKNOWN_ARGUMENT,
                        format!("extra argument {word}"),
                    ))
                }
            }
        }

        let origin_args = OriginArgs {
            adr,
            rfc,
            limitation,
            obligation,
            question,
            produces,
            timebox,
            superseded,
            justification,
            violated,
            intake,
        };
        // Все недостающие обязательные флаги называются разом, а не по одному за вызов.
        let missing =
            checks::missing_flags(id.is_some(), origin_type.as_deref(), |flag| match flag {
                "--slice" => slice.is_some(),
                "--title" => title.is_some(),
                "--outcome" => outcome.is_some(),
                "--taxon" => taxon.is_some(),
                "--radius" => radius.is_some(),
                "--origin" => origin_type.is_some(),
                other => origin_args.given(other),
            });
        if !missing.is_empty() {
            return Err(checks::missing_refusal(&missing));
        }
        let (Some(id), Some(slice), Some(title), Some(outcome), Some(taxon), Some(radius)) =
            (id, slice, title, outcome, taxon, radius)
        else {
            return Err(checks::missing_refusal(&[]));
        };
        if !id.starts_with("w-") {
            return Err(usage(
                code::NOT_WORK_ID,
                format!("{id} is not a work id of the form w-slug"),
            ));
        }
        let radius = checks::normalize_radius(&radius)?;
        checks::ensure_toil_within_local(origin_type.as_deref(), &radius)?;
        let origin = parse_origin(origin_type.as_deref(), &origin_args)?;

        Ok(WorkSpec {
            id,
            slice,
            title,
            outcome,
            taxon,
            radius,
            origin,
            cycles,
        })
    }

    fn render(&self, form: Form) -> String {
        let slice = ident(&self.slice);
        let origin = self.render_origin();
        format!(
            "use crate::taxonomy::Subsystem;\n{imports}{work}({id:?},\n    title: NonEmptyStr::new({title}),\n    slice: crate::slice::{slice},\n    origin: {origin},\n    taxon: taxon!(Subsystem, {taxon}),\n    radius: BlastRadius::{radius},\n    outcome: NonEmptyStr::new({outcome}),\n);\n",
            imports = form.imports(matches!(self.origin, Origin::Inquiry { .. })),
            work = form.work_macro(),
            id = self.id,
            title = rust_string(&self.title),
            slice = slice,
            origin = origin,
            taxon = self.taxon,
            radius = self.radius,
            outcome = rust_string(&self.outcome),
        )
    }

    fn render_origin(&self) -> String {
        match &self.origin {
            Origin::Decision(adr) => {
                format!("WorkOrigin::Decision(crate::adr::{})", ident(adr))
            }
            Origin::Specification(rfc) => {
                format!("WorkOrigin::Specification(crate::rfc::{})", ident(rfc))
            }
            Origin::Divergence { rfc, limitation } => format!(
                "WorkOrigin::Divergence {{ specification: crate::rfc::{}, limitation: crate::limitation::{} }}",
                ident(rfc),
                ident(limitation)
            ),
            Origin::Defect { rfc, violated } => format!(
                "WorkOrigin::Defect {{ specification: crate::rfc::{}, violated: NonEmptyStr::new({}) }}",
                ident(rfc),
                rust_string(violated)
            ),
            Origin::Inquiry {
                question,
                produces,
                timebox,
            } => format!(
                "WorkOrigin::Inquiry {{ question: NonEmptyStr::new({}), produces: InquiryOutcome::{}, timebox_days: NonZeroU16::new({timebox}).unwrap() }}",
                rust_string(question),
                produces
            ),
            Origin::Retirement(superseded) => format!(
                "WorkOrigin::Retirement(crate::superseded::{})",
                ident(superseded)
            ),
            Origin::Obligation(obligation) => format!(
                "WorkOrigin::Obligation(crate::obligation::{})",
                ident(obligation)
            ),
            Origin::Request(intake) => {
                format!("WorkOrigin::Request(crate::intake::{})", ident(intake))
            }
            Origin::Toil(justification) => format!(
                "WorkOrigin::Toil {{ justification: NonEmptyStr::new({}) }}",
                rust_string(justification)
            ),
        }
    }
}

fn parse_origin(
    origin_type: Option<&str>,
    args: &OriginArgs,
) -> Result<Origin, crate::work::Refusal> {
    match origin_type {
        Some("decision") => Ok(Origin::Decision(args.adr.clone().ok_or_else(|| {
            usage(code::USAGE, "--origin decision needs --adr <adr-slug>")
        })?)),
        Some("specification") => Ok(Origin::Specification(args.rfc.clone().ok_or_else(|| {
            usage(code::USAGE, "--origin specification needs --rfc <rfc-slug>")
        })?)),
        Some("obligation") => Ok(Origin::Obligation(args.obligation.clone().ok_or_else(|| {
            usage(code::USAGE, "--origin obligation needs --obligation <o-slug>")
        })?)),
        Some("divergence") => Ok(Origin::Divergence {
            rfc: args
                .rfc
                .clone()
                .ok_or_else(|| usage(code::USAGE, "--origin divergence needs --rfc <rfc-slug>"))?,
            limitation: args
                .limitation
                .clone()
                .ok_or_else(|| usage(code::USAGE, "--origin divergence needs --limitation <l-slug>"))?,
        }),
        Some("defect") => Ok(Origin::Defect {
            rfc: args
                .rfc
                .clone()
                .ok_or_else(|| usage(code::USAGE, "--origin defect needs --rfc <rfc-slug>"))?,
            violated: args
                .violated
                .clone()
                .filter(|text| !text.trim().is_empty())
                .ok_or_else(|| usage(code::USAGE, "--origin defect needs a non-empty --violated <text>"))?,
        }),
        Some("inquiry") => {
            let produces = args
                .produces
                .clone()
                .ok_or_else(|| usage(code::USAGE, "--origin inquiry needs --produces"))?;
            if !matches!(produces.as_str(), "Adr" | "Rfc" | "Measurement") {
                return Err(usage(code::USAGE, "--produces is Adr, Rfc or Measurement"));
            }
            let timebox = args
                .timebox
                .as_deref()
                .and_then(|value| value.parse::<u16>().ok())
                .ok_or_else(|| usage(code::USAGE, "--origin inquiry needs --timebox <days>"))?;
            Ok(Origin::Inquiry {
                question: args
                    .question
                    .clone()
                    .ok_or_else(|| usage(code::USAGE, "--origin inquiry needs --question"))?,
                produces,
                timebox,
            })
        }
        Some("retirement") => Ok(Origin::Retirement(
            args.superseded
                .clone()
                .ok_or_else(|| usage(code::USAGE, "--origin retirement needs --superseded <adr-slug>"))?,
        )),
        Some("request") => Ok(Origin::Request(args.intake.clone().ok_or_else(|| {
            usage(code::USAGE, "--origin request needs --intake <i-slug>")
        })?)),
        Some("toil") => Ok(Origin::Toil(args.justification.clone().ok_or_else(|| {
            usage(code::USAGE, "--origin toil needs --justification")
        })?)),
        Some(other) => Err(usage(
            code::USAGE,
            format!(
                "--origin is decision, specification, divergence, defect, request, inquiry, retirement, obligation or toil, not {other}"
            ),
        )),
        None => Err(usage(code::USAGE, "--origin is required")),
    }
}

/// Таксон из таксономии проекта (`doc/taxonomy.rs`, ось `Subsystem`): имя
/// без учёта регистра приводится к записи таксономии; чужое — отказ со
/// списком допустимых значений.
fn resolve_taxon(repo: &crate::git::Repo, value: &str) -> Result<String, crate::work::Refusal> {
    let file = repo.config.taxonomy();
    let text = fs::read_to_string(repo.root.join(&file))
        .map_err(|error| usage(code::USAGE, format!("taxonomy {file} not read: {error}")))?;
    let allowed = crate::message_rules::subsystem_values(&text);
    allowed
        .iter()
        .find(|name| name.eq_ignore_ascii_case(value))
        .cloned()
        .ok_or_else(|| {
            usage(
                code::USAGE,
                format!(
                    "--taxon is a Subsystem of {file}: {}, not {value}",
                    allowed.join(", ")
                ),
            )
        })
}

/// Строковый литерал Rust в двойных кавычках, с экранированием.
pub(crate) fn rust_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Rust-идентификатор из slug: дефисы заменяются подчёркиваниями.
fn ident(slug: &str) -> String {
    slug.replace('-', "_")
}

#[cfg(test)]
#[path = "work_new_tests.rs"]
mod tests;
