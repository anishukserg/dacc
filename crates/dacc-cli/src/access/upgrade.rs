//! `cargo dacc upgrade [[<from>] <to>] [--registry] [--full] [--format json]` — шаги повышения
//! версии из записей upgrade! (решение 44) с признаком действия (решение 76, работа
//! w-upgrade-action): проект при обновлении читает только то, что от него требуется.
//!
//! Записи берутся из тех, что поставляются с инструментом (работа w-upgrade-steps-shipped,
//! `access::upgrade_source`): им не нужен реестр, и команда работает в любом дереве и вне
//! репозитория. `--registry` читает `<doc>/upgrade` дерева: свои записи проекта. Без слов
//! диапазон идёт от закрепления дерева до инструмента. Пустой выбор называет причину.
//!
//! Сначала обязательные записи (`Required` и `Unmarked`: про запись старой формы
//! нельзя сказать, что делать нечего), затем остальные — по строке на запись:
//! идентификатор и начало subject. Первая строка называет число тех и других.
//!
//! Обязательные показаны с текстом how, если все они умещаются в потолок читающих
//! команд (8 КБ, `--full` его снимает); тогда режется только хвост строк без действия.
//! Если не умещаются, то все обязательные идут по строке (`id [действие, версия] начало
//! subject`), за ними — строка, как прочесть how (`cargo dacc show <id>` и `--full`), а
//! остальные идут после, пока хватает потолка: how показан у всех обязательных или ни
//! у одной. Строка усечения `shown X of Y` касается остальных; обязательные режутся,
//! только если одних их строк больше потолка, и тогда она называет их число. В
//! машинном формате ответ — объект `dacc-upgrade` в `data.upgrade` исхода: у каждой
//! записи есть `action`, `how_shown` говорит, показан ли текст how, `source` называет
//! источник, а `note` — причину пустого ответа.

use super::form::{clip, fit, json_string, limit, Cut, ACCESS_LIMIT};
use super::upgrade_source::{choose, Chosen};
use crate::format::{self, Format};
use crate::work::{usage, usage_of, Refusal};
use crate::work_upgrade::UpgradeRecord;
use crate::{code, outcome};
use std::ffi::OsString;

/// Наибольшая длина начала subject в ответе и в перечне `ls upgrade`: subject
/// записей бывает в килобайты, и целиком он живёт в `cargo dacc show <id>`.
const SUBJECT_HEAD: usize = 100;

/// Начало subject одной строкой: пробельные цепочки сжаты, обрезка — по границе
/// символа и названа многоточием.
pub(super) fn subject_head(subject: &str) -> String {
    let flat = subject.split_whitespace().collect::<Vec<_>>().join(" ");
    clip(&flat, SUBJECT_HEAD)
}

/// Аргументы команды: диапазон выпусков, источник записей, снятие потолка и формат.
struct Args {
    from: Option<String>,
    to: Option<String>,
    /// `--registry`: записи `<doc>/upgrade` дерева вместо поставляемых с инструментом.
    registry: bool,
    full: bool,
    format: Format,
}

impl Args {
    fn parse(args: &[OsString]) -> Result<Args, Refusal> {
        let (mut words, mut full, mut format) = (Vec::new(), false, Format::Text);
        let mut registry = false;
        let mut rest = args.iter().map(|arg| arg.to_string_lossy().into_owned());
        while let Some(word) = rest.next() {
            match word.as_str() {
                "--full" => full = true,
                "--registry" => registry = true,
                "--format" => {
                    let value = rest.next().ok_or_else(|| {
                        usage(code::FORMAT_CHOICE, "--format needs `json` or `text`")
                    })?;
                    format = format::parse(&value)
                        .map_err(|problem| usage(code::FORMAT_CHOICE, problem))?;
                }
                flag if flag.starts_with("--") => {
                    return Err(usage(
                        code::USAGE,
                        format!("{} — unknown argument {flag}", usage_of("upgrade")),
                    ));
                }
                _ => words.push(word),
            }
        }
        let mut words = words.into_iter();
        let (first, second, extra) = (words.next(), words.next(), words.next());
        if extra.is_some() {
            return Err(usage(code::USAGE, usage_of("upgrade")));
        }
        // Одно слово — выпуск `to`, два — диапазон `from`, `to`.
        let (from, to) = match (first, second) {
            (Some(from), Some(to)) => (Some(from), Some(to)),
            (first, _) => (None, first),
        };
        Ok(Args {
            from,
            to,
            registry,
            full,
            format,
        })
    }

    /// Слова диапазона, как их набрали: по ним строка усечения называет команду.
    fn words(&self) -> String {
        [self.from.as_deref(), self.to.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ")
    }
}

pub(super) fn run(args: &[OsString]) -> Result<u8, Refusal> {
    let args = Args::parse(args)?;
    if args.format == Format::Xml {
        return Err(usage(
            code::FORMAT_CHOICE,
            "xml is supported by map and where",
        ));
    }
    let chosen = choose(
        args.from.as_deref(),
        args.to.as_deref(),
        args.registry,
        &args.words(),
    )?;
    // Обязательные раньше остальных, порядок внутри каждой группы прежний: по
    // версии выпуска, затем по имени файла.
    let (mut steps, other): (Vec<&UpgradeRecord>, Vec<&UpgradeRecord>) = chosen
        .records
        .iter()
        .partition(|record| record.action.is_required());
    let required = steps.len();
    steps.extend(other);
    let answer = Answer {
        args: &args,
        chosen: &chosen,
        steps: &steps,
        required,
    };
    match args.format {
        Format::Json => outcome::data("upgrade", answer.json()),
        _ if steps.is_empty() => {
            let fallback = format!("no upgrade steps for {}", chosen.range.label());
            println!("{}", chosen.note.as_deref().unwrap_or(&fallback));
        }
        Format::Text | Format::Xml => print!("{}", answer.text()),
    }
    Ok(0)
}

/// Выбранные записи: обязательные первыми, и их число.
struct Answer<'a> {
    args: &'a Args,
    chosen: &'a Chosen,
    steps: &'a [&'a UpgradeRecord],
    required: usize,
}

/// Как показаны обязательные записи: с текстом how или одной строкой. Третьего нет:
/// how показан у всех обязательных или ни у одной, поэтому поведение предсказуемо.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shape {
    How,
    Lines,
}

impl Answer<'_> {
    /// Ответ текстом: первая строка со счётом; обязательные с how, если все они
    /// умещаются в потолок, иначе по строке и строка о том, как прочесть how; затем
    /// остальные по строке и, при усечении, строка `shown X of Y`.
    fn text(&self) -> String {
        let limit = limit(self.args.full);
        let total = self.steps.len();
        let required = self.required;
        // Все обязательные с how, и ни одной остальной (с подвалом усечения, если
        // остальные есть): умещается — режутся только остальные.
        let whole = Cut {
            shown: required,
            total,
        };
        if self.render_text(Shape::How, whole).len() <= limit {
            return fit(total - required, limit, |cut| {
                let shown = required + cut.shown;
                self.render_text(Shape::How, Cut { shown, total })
            });
        }
        fit(total, limit, |cut| self.render_text(Shape::Lines, cut))
    }

    fn render_text(&self, shape: Shape, cut: Cut) -> String {
        let mut out = format!(
            "{}: {} required, {} other\n",
            self.chosen.range.label(),
            self.required,
            self.steps.len() - self.required
        );
        let shown_required = cut.shown.min(self.required);
        if shown_required > 0 {
            out.push_str("\nrequired:\n");
            for record in &self.steps[..shown_required] {
                out.push_str(&format!(
                    "{} [{}, {}] {}\n",
                    record.id(),
                    record.action.name(),
                    record.to,
                    subject_head(&record.subject)
                ));
                if shape == Shape::How {
                    out.push_str(&format!("  {}\n", record.how));
                }
            }
            if shape == Shape::Lines {
                out.push_str(&format!(
                    "the how of a step: cargo dacc show <id>; all of them: cargo dacc upgrade {}--full\n",
                    self.words_prefix()
                ));
            }
        }
        if cut.shown > self.required {
            out.push_str("\nother (nothing to do; the whole record: cargo dacc show <id>):\n");
            for record in &self.steps[self.required..cut.shown] {
                out.push_str(&format!(
                    "{} [{}] {}\n",
                    record.id(),
                    record.to,
                    subject_head(&record.subject)
                ));
            }
        }
        if cut.truncated() {
            out.push_str(&self.footer(cut));
        }
        out
    }

    /// Флаг источника и слова диапазона, как их набрали, каждое с пробелом после, либо пусто:
    /// перед `--full` в команде, которую ответ предлагает повторить.
    fn words_prefix(&self) -> String {
        let flag = if self.args.registry {
            "--registry "
        } else {
            ""
        };
        let words = self.args.words();
        if words.is_empty() {
            flag.to_owned()
        } else {
            format!("{flag}{words} ")
        }
    }

    /// Строка усечения: сколько записей показано, сколько из них обязательных не
    /// хватает и как получить остальное.
    fn footer(&self, cut: Cut) -> String {
        let hidden = self.required.saturating_sub(cut.shown);
        let note = if hidden > 0 {
            format!(" ({hidden} required not shown)")
        } else {
            String::new()
        };
        format!(
            "shown {} of {} steps{note}; the rest: cargo dacc upgrade {}--full\n",
            cut.shown,
            cut.total,
            self.words_prefix()
        )
    }

    /// Ответ машинным форматом: у каждой записи `action`; how — у обязательных, когда
    /// он показан (`how_shown`), иначе и у них `null`. Потолок судит весь исход:
    /// объект занимает то, что осталось от конверта вокруг него. Сжатый ответ
    /// (`how_shown` false) всегда `truncated`: текста how в нём нет.
    fn json(&self) -> String {
        let room = if self.args.full {
            usize::MAX
        } else {
            outcome::headroom("upgrade", 0, "upgrade", ACCESS_LIMIT)
        };
        let total = self.steps.len();
        let required = self.required;
        let whole = Cut {
            shown: required,
            total,
        };
        if self.render_json(Shape::How, whole).len() <= room {
            return fit(total - required, room, |cut| {
                let shown = required + cut.shown;
                self.render_json(Shape::How, Cut { shown, total })
            });
        }
        fit(total, room, |cut| self.render_json(Shape::Lines, cut))
    }

    fn render_json(&self, shape: Shape, cut: Cut) -> String {
        let steps: Vec<String> = self.steps[..cut.shown]
            .iter()
            .map(|record| {
                let how = (shape == Shape::How && record.action.is_required())
                    .then_some(record.how.as_str());
                format!(
                    "{{\"id\": {}, \"to\": {}, \"action\": {}, \"subject\": {}, \"how\": {}}}",
                    json_string(record.id()),
                    json_string(&record.to),
                    json_string(record.action.name()),
                    json_string(&subject_head(&record.subject)),
                    outcome::optional(how)
                )
            })
            .collect();
        format!(
            "{{\"schema\": \"dacc-upgrade\", \"source\": {}, \"from\": {}, \"to\": {}, \"required\": {}, \"other\": {}, \"steps\": [{}], \"how_shown\": {}, \"shown\": {}, \"total\": {}, \"truncated\": {}, \"note\": {}}}",
            json_string(self.chosen.source.name()),
            outcome::optional(self.chosen.range.from.as_deref()),
            outcome::optional(self.chosen.range.to.as_deref()),
            self.required,
            self.steps.len() - self.required,
            steps.join(", "),
            shape == Shape::How,
            cut.shown,
            cut.total,
            cut.truncated() || shape == Shape::Lines,
            outcome::optional(self.chosen.note.as_deref())
        )
    }
}
