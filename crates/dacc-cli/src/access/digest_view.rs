//! Вид digest — человеку и машине — с потолком в байтах (RFC-0004, решение 73,
//! работа w-access-budgets). Digest тяжёл не числом ошибок, а числом их мест:
//! журнал на 583 ошибки несёт 79 различных пар «код и текст», и ответ с
//! каждым местом был почти равен журналу. Сообщения уже свёрнуты по паре
//! (`Digest::merge`), а тут ответ собирается уже усечённым [`fit`] — по длине
//! готового ответа.
//!
//! Порядок записей при усечении — порядок их важности: ошибки (корневые
//! причины идут раньше производных: сообщения хранят порядок появления, а
//! производные свидетельства `Digest::settle` дописывает в конец), затем
//! упавшие тесты, затем предупреждения, затем нечитанные файлы. Вытесняется
//! хвост этого порядка, то есть предупреждения первыми. Усечение не прячет
//! провал: числа всех ошибок и упавших тестов берутся из полного digest, а не
//! из показанного, и подвал усечения называет их; строки `suppressed` и
//! `source:` остаются всегда.

use super::digest::{tests_ran, Counts};
use super::digest_parse::{Digest, Fail, Msg};
use super::form::{clip, fit, Cut};
use crate::format::string;

/// Наибольшая длина одного поля записи (заголовок, имя, суть) в усечённом
/// ответе: запись неделима, и без запаса одна запись необычной длины выбила бы
/// ответ за потолок.
const FIELD_MAX: usize = 300;

/// Поля объекта `dacc-digest`, значения `data.digest` исхода.
pub(super) struct Data<'a> {
    pub(super) files: usize,
    pub(super) source: &'a str,
    pub(super) digest: &'a Digest,
    pub(super) unread: &'a [String],
}

/// Сколько различных мест свёрнутого сообщения обычный ответ называет сам; про
/// остальные он говорит числом, а все места даёт `--full`.
const PLACES_NAMED: usize = 3;

/// Запись ответа: строка текста и объект JSON.
struct Entry {
    text: String,
    json: String,
    /// Мест у сообщения больше, чем ответ назвал: остальные — в `--full`.
    partial: bool,
}

/// Записи ответа по классам, в порядке важности.
struct Entries {
    errors: Vec<Entry>,
    failed: Vec<Entry>,
    warnings: Vec<Entry>,
    unread: Vec<Entry>,
}

impl Entries {
    fn total(&self) -> usize {
        self.errors.len() + self.failed.len() + self.warnings.len() + self.unread.len()
    }

    /// Первые `shown` записей по порядку важности, разложенные по классам.
    fn split(&self, shown: usize) -> (usize, usize, usize, usize) {
        let mut left = shown;
        let mut take = |len: usize| {
            let taken = left.min(len);
            left -= taken;
            taken
        };
        (
            take(self.errors.len()),
            take(self.failed.len()),
            take(self.warnings.len()),
            take(self.unread.len()),
        )
    }
}

fn joined(entries: &[Entry], json: bool) -> String {
    let parts: Vec<&str> = entries
        .iter()
        .map(|entry| {
            if json {
                entry.json.as_str()
            } else {
                entry.text.as_str()
            }
        })
        .collect();
    parts.join(if json { "," } else { "" })
}

/// Сообщение компилятора строкой текста. Единичное — прежней формой
/// `kind[код] файл:строка заголовок`; свёрнутое — одной строкой с числом и
/// местами: `kind[код] заголовок (×N, at место, место, место, +K more)`. Без
/// `--full` названы первые три различных места и сказано, сколько ещё; с ним — все.
/// Второе — признак, что мест больше, чем названо.
fn msg_text(kind: &str, msg: &Msg, head: &str, every_place: bool) -> (String, bool) {
    let code = msg.code.as_deref().unwrap_or("-");
    if msg.count == 1 {
        let place = if msg.file.is_empty() {
            String::new()
        } else {
            format!(" {}:{}", msg.file, msg.line)
        };
        return (format!("{kind}[{code}]{place} {head}\n"), false);
    }
    let places = msg.places();
    let named = if every_place {
        places.len()
    } else {
        places.len().min(PLACES_NAMED)
    };
    let mut at: Vec<String> = places[..named]
        .iter()
        .map(|(spot, _)| format!("{}:{}:{}", spot.file, spot.line, spot.column))
        .collect();
    let more = places.len() - named;
    if more > 0 {
        at.push(format!("+{more} more"));
    }
    let at = if at.is_empty() {
        String::new()
    } else {
        format!(", at {}", at.join(", "))
    };
    (
        format!("{kind}[{code}] {head} (×{}{at})\n", msg.count),
        more > 0,
    )
}

/// Запись сообщения в JSON: шесть полей, место одно.
fn record_json(
    code: Option<&str>,
    place: (&str, usize, usize),
    head: &str,
    count: usize,
) -> String {
    format!(
        "{{\"code\":{},\"file\":{},\"line\":{},\"column\":{},\"head\":{},\"count\":{}}}",
        code.map_or_else(|| "null".to_owned(), string),
        string(place.0),
        place.1,
        place.2,
        string(head),
        count
    )
}

/// Записи сообщения для JSON с `--full`: по записи на каждое различное место, с
/// числом повторов на нём, — форма до свёртки. Повторы без места, если они были,
/// идут последней записью без места, и сумма чисел остаётся `count`.
fn place_records(msg: &Msg, head: &str) -> Vec<Entry> {
    let code = msg.code.as_deref();
    let record = |place: (&str, usize, usize), count: usize| Entry {
        text: String::new(),
        json: record_json(code, place, head, count),
        partial: false,
    };
    let mut records: Vec<Entry> = msg
        .places()
        .iter()
        .map(|(spot, count)| record((&spot.file, spot.line, spot.column), *count))
        .collect();
    if msg.count > msg.spots.len() {
        records.push(record(("", 0, 0), msg.count - msg.spots.len()));
    }
    records
}

fn fail_entry(fail: &Fail, field: &dyn Fn(&str) -> String) -> Entry {
    let (name, place, detail) = (field(&fail.name), field(&fail.place), field(&fail.detail));
    let at = if place.is_empty() {
        String::new()
    } else {
        format!(" at {place}")
    };
    let why = if detail.is_empty() {
        String::new()
    } else {
        format!(" — {detail}")
    };
    Entry {
        text: format!("failed {name}{at}{why}\n"),
        json: format!(
            "{{\"name\":{},\"place\":{},\"detail\":{}}}",
            string(&name),
            string(&place),
            string(&detail)
        ),
        partial: false,
    }
}

/// Число с существительным: «1 error», «2 errors».
fn counted(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// Итог тестов в строке `suppressed`: пропущенные nextest называются
/// `skipped`, игнорированные libtest — `ignored`, и есть оба — печатаются оба.
/// Журнал, который тестов не называет, о них молчит.
fn counts_text(digest: &Digest, counts: Counts) -> String {
    match (counts, tests_ran(digest)) {
        (Counts::Checked, false) => "no test ran, ".to_owned(),
        (_, true) => {
            let (passed, skipped) = (digest.passed, digest.skipped);
            // В `ignored` пропущенные nextest входят: libtest-овых — остаток.
            let ignored = digest.ignored.saturating_sub(skipped);
            match (digest.nextest, ignored) {
                (false, _) => format!("passed {passed}, ignored {ignored}, "),
                (true, 0) => format!("passed {passed}, skipped {skipped}, "),
                (true, _) => format!("passed {passed}, ignored {ignored}, skipped {skipped}, "),
            }
        }
        (Counts::Named, false) => String::new(),
    }
}

impl Data<'_> {
    /// Записи ответа; при потолке длинные поля ужаты, без него — нет, и сообщение
    /// называет все места: текстом в строке, JSON — записью на место.
    fn entries(&self, capped: bool, json: bool) -> Entries {
        let field = |text: &str| {
            if capped {
                clip(text, FIELD_MAX)
            } else {
                text.to_owned()
            }
        };
        let messages = |kind: &str, list: &[Msg]| -> Vec<Entry> {
            list.iter()
                .flat_map(|msg| {
                    let head = field(&msg.head);
                    if json && !capped {
                        return place_records(msg, &head);
                    }
                    let (text, partial) = msg_text(kind, msg, &head, !capped);
                    let place = (msg.file.as_str(), msg.line, msg.column);
                    let json = record_json(msg.code.as_deref(), place, &head, msg.count);
                    vec![Entry {
                        text,
                        json,
                        partial,
                    }]
                })
                .collect()
        };
        Entries {
            errors: messages("error", &self.digest.errors),
            failed: self
                .digest
                .failed
                .iter()
                .map(|fail| fail_entry(fail, &field))
                .collect(),
            warnings: messages("warning", &self.digest.warnings),
            unread: self
                .unread
                .iter()
                .map(|file| Entry {
                    text: format!("not understood: {file}\n"),
                    json: string(file),
                    partial: false,
                })
                .collect(),
        }
    }

    /// Сколько ошибок и предупреждений насчитал разбор — с повторами. Берётся из
    /// полного digest, а не из показанных записей.
    fn tallies(&self) -> (usize, usize) {
        let sum = |list: &[Msg]| list.iter().map(|msg| msg.count).sum::<usize>();
        (sum(&self.digest.errors), sum(&self.digest.warnings))
    }

    /// Человеку: перечень (ошибки, упавшие, предупреждения), итог со строкой
    /// `suppressed`, нечитанные файлы, `source:`, разделы `extras`, а при
    /// усечении — строка `shown X of Y`, последняя перед вердиктом. `room` —
    /// сколько байт остаётся ответу за вычетом уже напечатанного и вердикта;
    /// `None` — потолок снят.
    #[dacc_derive::doc_anchor(id = "digest-names-source-and-suppressed")]
    pub(super) fn text(&self, counts: Counts, extras: &str, room: Option<usize>) -> String {
        let entries = self.entries(room.is_some(), false);
        let (errors, warnings) = self.tallies();
        fit(entries.total(), room.unwrap_or(usize::MAX), |cut| {
            let (e, f, w, u) = entries.split(cut.shown);
            let mut out = joined(&entries.errors[..e], false);
            out.push_str(&joined(&entries.failed[..f], false));
            out.push_str(&joined(&entries.warnings[..w], false));
            out.push_str(&format!(
                "{}suppressed {} of {} lines in {} file{}\n",
                counts_text(self.digest, counts),
                self.digest.suppressed,
                self.digest.lines,
                self.files,
                if self.files == 1 { "" } else { "s" }
            ));
            out.push_str(&joined(&entries.unread[..u], false));
            out.push_str(&format!("source: {}\n", self.source));
            out.push_str(extras);
            // Мест названо меньше, чем есть: даже без усечения ответ говорит, как
            // получить все; при усечении то же говорит строка `shown`.
            let partial = (entries.errors[..e].iter())
                .chain(&entries.warnings[..w])
                .filter(|entry| entry.partial)
                .count();
            if partial > 0 && !cut.truncated() {
                let who = if partial == 1 {
                    "1 entry names fewer places than it repeats".to_owned()
                } else {
                    format!("{partial} entries name fewer places than they repeat")
                };
                out.push_str(&format!(
                    "places: {who}; every place: cargo dacc digest {} --full\n",
                    self.source
                ));
            }
            if cut.truncated() {
                let (failed, source) = (self.digest.failed.len(), self.source);
                out.push_str(&format!(
                    "shown {} of {} entries ({}, {}, {} in all); the rest: cargo dacc digest {source} --full\n",
                    cut.shown,
                    cut.total,
                    counted(errors, "error", "errors"),
                    counted(failed, "failed test", "failed tests"),
                    counted(warnings, "warning", "warnings"),
                ));
            }
            out
        })
    }

    /// Машине: объект `dacc-digest`. Поля `shown`, `total` и `truncated` — те же
    /// записи, что и в тексте; `errors`, `warnings` и `failed_tests` — числа
    /// всего digest. `room` — сколько байт остаётся объекту в исходе.
    #[dacc_derive::doc_anchor(id = "digest-json-names-source-and-suppressed")]
    pub(super) fn json(&self, room: Option<usize>) -> String {
        let entries = self.entries(room.is_some(), true);
        let (errors, warnings) = self.tallies();
        fit(entries.total(), room.unwrap_or(usize::MAX), |cut: Cut| {
            let (e, f, w, u) = entries.split(cut.shown);
            format!(
                "{{\"schema\":\"dacc-digest\",\"ok\":{},\"files\":{},\"source\":{},\"lines\":{},\"errors\":{},\"warnings\":{},\"messages\":{{\"errors\":[{}],\"warnings\":[{}]}},\"failed_tests\":{},\"failed\":[{}],\"passed\":{},\"ignored\":{},\"suppressed\":{},\"unread\":[{}],\"shown\":{},\"total\":{},\"truncated\":{}}}",
                errors == 0 && self.digest.failed.is_empty(),
                self.files,
                string(self.source),
                self.digest.lines,
                errors,
                warnings,
                joined(&entries.errors[..e], true),
                joined(&entries.warnings[..w], true),
                self.digest.failed.len(),
                joined(&entries.failed[..f], true),
                self.digest.passed,
                self.digest.ignored,
                self.digest.suppressed,
                joined(&entries.unread[..u], true),
                cut.shown,
                cut.total,
                cut.truncated()
            )
        })
    }
}
