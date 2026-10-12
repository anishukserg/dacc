//! События журнала: предмет, время, вид и поля вида.
//!
//! Событие `landed` ссылается на коммит работы полем `commit`. Значение
//! [`SELF_COMMIT`] (`self`) — приземление в одном коммите с содержанием
//! (ADR-2026-063, команда `work done`): коммит с таким событием ещё не
//! существует, когда событие пишется, поэтому назвать его хэш нельзя. Правило
//! значения `self`:
//!
//! - `tree` — хэш дерева без журнала коммита, который вносит событие;
//! - событие допустимо только с доказательством калитки (`evidence` не
//!   `history`): работа начата, событие gate на том же дереве предшествует;
//! - свёртка считает такое приземление обычным приземлением;
//! - калитка сверяет `self` с историей: коммит, внёсший событие в журнал, найден
//!   в истории, и дерево без журнала у него равно `tree`; событие, которого в
//!   истории ещё нет, сверяется с деревом создаваемого коммита.

use crate::format::{self, Record};
pub use crate::proof::Proof;
use crate::time;

/// Предмет события: единица работы, срез или обязательство, адресуемый slug.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject {
    Work(String),
    Slice(String),
    /// Обязательство (решение 35). Событий у обязательства нет: погашение —
    /// приземлённая работа, а не событие журнала. Ось нужна для свёртки.
    Obligation(String),
}

impl Subject {
    /// Идентификатор в плане: `w-fix-gitignore`, `s-versioning` или `o-fix-x`.
    pub fn id(&self) -> &str {
        match self {
            Self::Work(slug) | Self::Slice(slug) | Self::Obligation(slug) => slug,
        }
    }

    /// Разбирает `w-fix-gitignore`, `s-versioning` или `o-fix-x`.
    pub fn parse(text: &str) -> Option<Subject> {
        match text.as_bytes() {
            [b'w', b'-', ..] => Some(Self::Work(text.to_owned())),
            [b's', b'-', ..] => Some(Self::Slice(text.to_owned())),
            [b'o', b'-', ..] => Some(Self::Obligation(text.to_owned())),
            _ => None,
        }
    }
}

/// Значение поля `commit` приземления в одном коммите с содержанием: коммит,
/// внёсший само событие (правило — в документации модуля).
pub const SELF_COMMIT: &str = "self";

/// Чем подтверждено приземление.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Evidence {
    /// Событием gate на том же дереве.
    Gate,
    /// Восстановлено из трейлеров истории, когда журнала ещё не было.
    History,
}

/// Вердикт калитки в событии gate (решение 22).
///
/// Журнал двуформатный: прежние события несут прозу, новые — структуру. Прозу
/// прежних событий журнал читает без правки — файл события неизменен.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateVerdict {
    /// Прозаический вердикт прежнего события (решение 19).
    Prose(String),
    /// Структурный вердикт нового события: пройденные шаги, их общее число,
    /// пропущенные, число прошедших атак и минимальный тулчейн. `msrv` есть
    /// только у полного яруса; ярус коммита минимальную версию не исполняет
    /// (решение 33), и `msrv` у него отсутствует.
    Structured {
        passed: usize,
        total: usize,
        skipped: Vec<String>,
        attacks: usize,
        msrv: Option<String>,
    },
}

/// Вид события и его поля.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    Started,
    Gate {
        gate: String,
        tree: String,
        verdict: GateVerdict,
        /// Профиль исполнителя (тезис 4 DACC.md). Прежние события его не
        /// несут, и это не ошибка; новые пишут его всегда.
        executor: Option<String>,
    },
    Landed {
        commit: String,
        tree: String,
        evidence: Evidence,
        /// Анти-вакуумные виды доказательства в порядке ключей события.
        proofs: Vec<Proof>,
        /// Профиль исполнителя, приземлившего работу; прежние события его не
        /// несут.
        executor: Option<String>,
    },
    Abandoned {
        reason: String,
    },
    Closed,
    /// Отмена события: позиция отменяемой записи и причина (ADR-2026-057).
    Void {
        voids: String,
        reason: String,
    },
}

impl Kind {
    /// Приземление в одном коммите с содержанием: `commit = "self"`.
    pub fn is_self_landed(&self) -> bool {
        matches!(self, Self::Landed { commit, .. } if commit == SELF_COMMIT)
    }

    /// Имя вида в файле и в имени файла.
    pub fn name(&self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::Gate { .. } => "gate",
            Self::Landed { .. } => "landed",
            Self::Abandoned { .. } => "abandoned",
            Self::Closed => "closed",
            Self::Void { .. } => "void",
        }
    }
}

/// Событие журнала.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    /// Путь файла от каталога журнала через `/` — имя события в сообщениях.
    pub file: String,
    pub subject: Subject,
    /// Время в UTC, `ГГГГ-ММ-ДДTЧЧ:ММ:ССZ`.
    pub at: String,
    pub kind: Kind,
}

impl Event {
    /// Новое событие с каноническим путём файла.
    pub fn new(subject: Subject, at: String, kind: Kind) -> Event {
        Event {
            file: relative_path(&subject, &at, &kind, 0),
            subject,
            at,
            kind,
        }
    }

    /// Событие из разобранного файла. Поля проверяются строго: лишнее,
    /// недостающее или неверно записанное поле — ошибка с названием поля.
    pub fn from_record(file: &str, record: &Record) -> Result<Event, String> {
        let (subject, at, kind) = parse_fields(record)?;
        let event = Event {
            file: file.to_owned(),
            subject,
            at,
            kind,
        };
        if !event.file_matches() {
            return Err(format!(
                "the file name does not match the event: expected {}",
                relative_path(&event.subject, &event.at, &event.kind, 0)
            ));
        }
        Ok(event)
    }

    /// Событие из таблицы одной записи журнала (решение 43): события адресуются
    /// позицией, а не именем файла, поэтому имя файла не сверяется.
    pub fn from_entry(record: &Record, index: usize) -> Result<Event, String> {
        let (subject, at, kind) = parse_fields(record)?;
        Ok(Event {
            file: format!("journal.toml#{index}"),
            subject,
            at,
            kind,
        })
    }

    /// Текст файла события.
    pub fn to_text(&self) -> String {
        let subject_key = match self.subject {
            Subject::Work(_) => "work",
            Subject::Slice(_) => "slice",
            Subject::Obligation(_) => "obligation",
        };
        let id = self.subject.id();
        let mut fields: Vec<(String, String)> = vec![
            ("event".to_owned(), self.kind.name().to_owned()),
            (subject_key.to_owned(), id.to_owned()),
            ("at".to_owned(), self.at.clone()),
        ];
        match &self.kind {
            Kind::Started | Kind::Closed => {}
            Kind::Gate {
                gate,
                tree,
                verdict,
                executor,
            } => {
                fields.push(("gate".to_owned(), gate.clone()));
                fields.push(("tree".to_owned(), tree.clone()));
                match verdict {
                    GateVerdict::Prose(verdict) => {
                        fields.push(("verdict".to_owned(), verdict.clone()));
                    }
                    GateVerdict::Structured {
                        passed,
                        total,
                        skipped,
                        attacks,
                        msrv,
                    } => {
                        fields.push(("passed".to_owned(), passed.to_string()));
                        fields.push(("total".to_owned(), total.to_string()));
                        if !skipped.is_empty() {
                            fields.push(("skipped".to_owned(), skipped.join(", ")));
                        }
                        fields.push(("attacks".to_owned(), attacks.to_string()));
                        if let Some(msrv) = msrv {
                            fields.push(("msrv".to_owned(), msrv.clone()));
                        }
                    }
                }
                if let Some(executor) = executor {
                    fields.push(("executor".to_owned(), executor.clone()));
                }
            }
            Kind::Landed {
                commit,
                tree,
                evidence,
                proofs,
                executor,
            } => {
                fields.push(("commit".to_owned(), commit.clone()));
                fields.push(("tree".to_owned(), tree.clone()));
                if *evidence == Evidence::History {
                    fields.push(("evidence".to_owned(), "history".to_owned()));
                }
                for key in ["red_before", "mutation_proof", "anti_vacuum"] {
                    if let Some(proof) = proofs.iter().find(|proof| proof.key() == key) {
                        fields.push((key.to_owned(), proof.subject().to_owned()));
                    }
                }
                if let Some(executor) = executor {
                    fields.push(("executor".to_owned(), executor.clone()));
                }
            }
            Kind::Abandoned { reason } => fields.push(("reason".to_owned(), reason.clone())),
            Kind::Void { voids, reason } => {
                fields.push(("voids".to_owned(), voids.clone()));
                fields.push(("reason".to_owned(), reason.clone()));
            }
        }
        format::render(&fields)
    }

    /// Текст события как таблицы `[[events]]` для одной записи журнала
    /// (решение 43): заголовок таблицы и плоские поля события.
    pub fn to_table(&self) -> String {
        format!("[[events]]\n{}", self.to_text())
    }

    /// Путь файла соответствует предмету, времени и виду события. При
    /// совпадении времени допускается числовой суффикс `-N`.
    fn file_matches(&self) -> bool {
        let canonical = relative_path(&self.subject, &self.at, &self.kind, 0);
        if self.file == canonical {
            return true;
        }
        let stem = canonical.strip_suffix(".toml").unwrap_or(&canonical);
        self.file
            .strip_prefix(stem)
            .and_then(|rest| rest.strip_prefix('-'))
            .and_then(|rest| rest.strip_suffix(".toml"))
            .is_some_and(|number| !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()))
    }
}

/// Поля события из записи: (subject, at, kind). Имя файла не участвует — его
/// сверяет `from_record`, а `from_entry` событий одной записи не сверяет.
fn parse_fields(record: &Record) -> Result<(Subject, String, Kind), String> {
    let name = record.get("event").ok_or("no event field")?;
    let (subject_key, own): (&str, &[&str]) = match name {
        "started" => ("work", &[]),
        "gate" => (
            "work",
            &[
                "gate", "tree", "verdict", "passed", "total", "skipped", "attacks", "msrv",
                "executor",
            ],
        ),
        "landed" => (
            "work",
            &[
                "commit",
                "tree",
                "evidence",
                "red_before",
                "mutation_proof",
                "anti_vacuum",
                "executor",
            ],
        ),
        "abandoned" => ("work", &["reason"]),
        "closed" => ("slice", &[]),
        // Предмет отмены — предмет отменяемого события: work или slice.
        "void" => (
            if record.get("slice").is_some() {
                "slice"
            } else {
                "work"
            },
            &["voids", "reason"],
        ),
        other => {
            return Err(format!(
                "unknown event `{other}`: started, gate, landed, abandoned, closed, void"
            ))
        }
    };
    for (key, _) in &record.fields {
        let known = key == "event" || key == "at" || key == subject_key;
        if !known && !own.contains(&key.as_str()) {
            return Err(format!("extra field `{key}` on a {name} event"));
        }
    }

    let subject_text = record
        .get(subject_key)
        .ok_or_else(|| format!("no {subject_key} field on a {name} event"))?;
    let subject = Subject::parse(subject_text)
        .filter(|subject| {
            matches!(
                (subject, subject_key),
                (Subject::Work(_), "work") | (Subject::Slice(_), "slice")
            )
        })
        .ok_or_else(|| {
            let example = if subject_key == "work" {
                "w-fix-gitignore"
            } else {
                "s-versioning"
            };
            format!("field {subject_key} is an identifier like {example}, not {subject_text:?}")
        })?;

    let at = record.get("at").ok_or("no at field")?;
    if !time::is_timestamp(at) {
        return Err(format!(
            "field at is a UTC time like 2026-09-11T03:15:00Z, not {at:?}"
        ));
    }

    let required = |key: &str| {
        record
            .get(key)
            .filter(|value| !value.trim().is_empty())
            .map(str::to_owned)
            .ok_or_else(|| format!("no non-empty field {key} on a {name} event"))
    };
    let number = |key: &str| {
        let value = required(key)?;
        value
            .parse::<usize>()
            .map_err(|_| format!("field {key} is a non-negative number, not {value:?}"))
    };
    let hash = |key: &str| {
        let value = required(key)?;
        if is_hash(&value) {
            Ok(value)
        } else {
            Err(format!(
                "field {key} is a git hash of 40 or 64 lowercase hexadecimal characters"
            ))
        }
    };
    // Профиль исполнителя необязателен: прежние события его не несут. Но
    // присутствующий ключ несёт непустое значение без пробелов.
    let executor = || match record.get("executor") {
        None => Ok(None),
        Some(_) => {
            let value = required("executor")?;
            if value.trim() == value && !value.contains(char::is_whitespace) {
                Ok(Some(value))
            } else {
                Err(format!(
                    "field executor is a profile slug without spaces, not {value:?}"
                ))
            }
        }
    };
    let kind = match name {
        "started" => Kind::Started,
        "gate" => Kind::Gate {
            gate: required("gate")?,
            executor: executor()?,
            tree: hash("tree")?,
            verdict: match record.get("verdict") {
                Some(verdict) => GateVerdict::Prose(verdict.to_owned()),
                None => GateVerdict::Structured {
                    passed: number("passed")?,
                    total: number("total")?,
                    skipped: record.get("skipped").map_or_else(Vec::new, |skipped| {
                        skipped
                            .split(',')
                            .map(str::trim)
                            .filter(|step| !step.is_empty())
                            .map(str::to_owned)
                            .collect()
                    }),
                    attacks: number("attacks")?,
                    msrv: record.get("msrv").map(str::to_owned),
                },
            },
        },
        "landed" => {
            let mut proofs = Vec::new();
            for (key, build) in [
                ("red_before", Proof::RedBefore as fn(String) -> Proof),
                ("mutation_proof", Proof::MutationProof),
                ("anti_vacuum", Proof::AntiVacuum),
            ] {
                // Вид без предмета невыразим: присутствующий ключ обязан нести
                // непустой предмет, иначе отказ с именем поля.
                if record.get(key).is_some() {
                    proofs.push(build(required(key)?));
                }
            }
            let evidence = match record.get("evidence") {
                None => Evidence::Gate,
                Some("history") => Evidence::History,
                Some(other) => {
                    return Err(format!("field evidence is only history, not {other:?}"))
                }
            };
            // `self` — приземление с доказательством калитки в собственном коммите;
            // у восстановленного из истории коммит назван хэшем.
            let commit = match record.get("commit") {
                Some(SELF_COMMIT) if evidence == Evidence::Gate => SELF_COMMIT.to_owned(),
                Some(SELF_COMMIT) => {
                    return Err("field commit is self only with the gate evidence".to_owned())
                }
                _ => hash("commit")?,
            };
            Kind::Landed {
                commit,
                tree: hash("tree")?,
                evidence,
                proofs,
                executor: executor()?,
            }
        }
        "abandoned" => Kind::Abandoned {
            reason: required("reason")?,
        },
        "void" => Kind::Void {
            voids: required("voids")?,
            reason: required("reason")?,
        },
        _ => Kind::Closed,
    };

    Ok((subject, at.to_owned(), kind))
}

/// Путь файла события от каталога журнала; `attempt` больше нуля добавляет
/// суффикс для событий с одинаковым временем.
pub fn relative_path(subject: &Subject, at: &str, kind: &Kind, attempt: u32) -> String {
    let compact: String = at.chars().filter(|c| *c != '-' && *c != ':').collect();
    let name = kind.name();
    let id = subject.id();
    if attempt == 0 {
        format!("{id}/{compact}-{name}.toml")
    } else {
        format!("{id}/{compact}-{name}-{attempt}.toml")
    }
}

fn is_hash(text: &str) -> bool {
    matches!(text.len(), 40 | 64)
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format;

    const TREE: &str = "0123456789abcdef0123456789abcdef01234567";

    fn event(file: &str, text: &str) -> Result<Event, String> {
        Event::from_record(file, &format::parse(text).unwrap())
    }

    #[test]
    fn every_kind_round_trips_through_its_file() {
        let at = "2026-09-11T03:15:00Z".to_owned();
        for (subject, kind) in [
            (Subject::Work("w-022".to_owned()), Kind::Started),
            (
                Subject::Work("w-022".to_owned()),
                Kind::Gate {
                    gate: "commit".into(),
                    tree: TREE.into(),
                    verdict: GateVerdict::Prose("GATE OK (11 из 11)".into()),
                    executor: None,
                },
            ),
            (
                Subject::Work("w-022".to_owned()),
                Kind::Gate {
                    gate: "commit".into(),
                    tree: TREE.into(),
                    verdict: GateVerdict::Structured {
                        passed: 11,
                        total: 12,
                        skipped: vec!["external names".to_owned()],
                        attacks: 20,
                        msrv: Some("1.83.0".to_owned()),
                    },
                    executor: None,
                },
            ),
            (
                Subject::Work("w-022".to_owned()),
                Kind::Landed {
                    commit: TREE.into(),
                    tree: TREE.into(),
                    evidence: Evidence::History,
                    proofs: Vec::new(),
                    executor: None,
                },
            ),
            (
                Subject::Work("w-022".to_owned()),
                Kind::Abandoned {
                    reason: "замещена работой 23".into(),
                },
            ),
            (Subject::Slice("s-007".to_owned()), Kind::Closed),
        ] {
            let written = Event::new(subject, at.clone(), kind);
            let read = event(&written.file, &written.to_text()).unwrap();
            assert_eq!(read, written);
        }
        assert_eq!(
            Event::new(Subject::Work("w-022".to_owned()), at, Kind::Started).file,
            "w-022/20260911T031500Z-started.toml"
        );
    }

    /// Журнал двуформатный (решение 22): прежнее событие с прозой и новое со
    /// структурой читаются одним и тем же разбором.
    #[test]
    fn prose_and_structured_gate_verdicts_are_both_read() {
        let prose = "event = \"gate\"\nwork = \"w-022\"\nat = \"2026-09-11T03:15:00Z\"\ngate = \"commit\"\ntree = \"0123456789abcdef0123456789abcdef01234567\"\nverdict = \"GATE OK (11 из 11)\"\n";
        let read = event("w-022/20260911T031500Z-gate.toml", prose).unwrap();
        assert_eq!(
            read.kind,
            Kind::Gate {
                gate: "commit".into(),
                tree: TREE.into(),
                verdict: GateVerdict::Prose("GATE OK (11 из 11)".into()),
                executor: None,
            }
        );

        let structured = "event = \"gate\"\nwork = \"w-022\"\nat = \"2026-09-11T03:15:00Z\"\ngate = \"commit\"\ntree = \"0123456789abcdef0123456789abcdef01234567\"\npassed = \"11\"\ntotal = \"12\"\nskipped = \"external names\"\nattacks = \"20\"\nmsrv = \"1.83.0\"\n";
        let read = event("w-022/20260911T031500Z-gate.toml", structured).unwrap();
        assert_eq!(
            read.kind,
            Kind::Gate {
                gate: "commit".into(),
                tree: TREE.into(),
                verdict: GateVerdict::Structured {
                    passed: 11,
                    total: 12,
                    skipped: vec!["external names".to_owned()],
                    attacks: 20,
                    msrv: Some("1.83.0".to_owned()),
                },
                executor: None,
            }
        );
    }

    /// Ярус коммита (решение 33): структурный вердикт без `msrv` читается и
    /// записывается без поля `msrv` — разница ярусов выразима без нового поля.
    #[test]
    fn commit_tier_verdict_omits_msrv_in_the_file() {
        let structured = "event = \"gate\"\nwork = \"w-022\"\nat = \"2026-09-11T03:15:00Z\"\ngate = \"commit\"\ntree = \"0123456789abcdef0123456789abcdef01234567\"\npassed = \"9\"\ntotal = \"9\"\nskipped = \"external names\"\nattacks = \"20\"\n";
        let read = event("w-022/20260911T031500Z-gate.toml", structured).unwrap();
        assert_eq!(
            read.kind,
            Kind::Gate {
                gate: "commit".into(),
                tree: TREE.into(),
                verdict: GateVerdict::Structured {
                    passed: 9,
                    total: 9,
                    skipped: vec!["external names".to_owned()],
                    attacks: 20,
                    msrv: None,
                },
                executor: None,
            }
        );
        assert_eq!(read.to_text(), structured);
    }

    #[test]
    fn fields_are_checked_strictly() {
        let file = "w-022/20260911T031500Z-started.toml";
        let base = "work = \"w-022\"\nat = \"2026-09-11T03:15:00Z\"\n";
        for (text, reason) in [
            (base.to_owned(), "no event field"),
            (format!("event = \"begun\"\n{base}"), "unknown event"),
            (
                format!("event = \"started\"\n{base}owner = \"x\"\n"),
                "extra field `owner`",
            ),
            (
                "event = \"started\"\nwork = \"s-022\"\nat = \"2026-09-11T03:15:00Z\"\n".to_owned(),
                "identifier like w-fix-gitignore",
            ),
            (
                "event = \"started\"\nwork = \"w-022\"\nat = \"вчера\"\n".to_owned(),
                "UTC time",
            ),
        ] {
            let error = event(file, &text).expect_err(&text);
            assert!(error.contains(reason), "{text}: {error}");
        }
        let gate = "event = \"gate\"\nwork = \"w-022\"\nat = \"2026-09-11T03:15:00Z\"\ngate = \"commit\"\ntree = \"XYZ\"\nverdict = \"ok\"\n";
        let error = event("w-022/20260911T031500Z-gate.toml", gate).unwrap_err();
        assert!(error.contains("field tree is a git hash"), "{error}");
    }

    #[test]
    fn file_name_must_match_the_event() {
        let text = "event = \"started\"\nwork = \"w-022\"\nat = \"2026-09-11T03:15:00Z\"\n";
        assert!(event("w-022/20260911T031500Z-started-2.toml", text).is_ok());
        let error = event("w0023/20260911T031500Z-started.toml", text).unwrap_err();
        assert!(
            error.contains("expected w-022/20260911T031500Z-started.toml"),
            "{error}"
        );
    }

    /// Решение 43: события одной записи журнала проходят круг через таблицы
    /// `[[events]]` — запись адресуется позицией, а не именем файла.
    #[test]
    fn events_round_trip_through_the_single_journal() {
        let landed = Kind::Landed {
            commit: TREE.into(),
            tree: TREE.into(),
            evidence: Evidence::Gate,
            proofs: Vec::new(),
            executor: None,
        };
        let events = [
            Event::new(
                Subject::Work("w-022".to_owned()),
                "2026-09-11T03:15:00Z".to_owned(),
                Kind::Started,
            ),
            Event::new(
                Subject::Work("w-022".to_owned()),
                "2026-09-11T03:15:01Z".to_owned(),
                landed.clone(),
            ),
        ];
        let text = events.iter().map(Event::to_table).collect::<String>();
        let records = crate::format::parse_events(&text).expect("массив таблиц");
        let read: Vec<Event> = records
            .iter()
            .enumerate()
            .map(|(index, record)| Event::from_entry(record, index).expect("событие"))
            .collect();
        assert_eq!(read[0].kind, Kind::Started);
        assert_eq!(read[1].kind, landed);
        assert_eq!(read[0].file, "journal.toml#0");
        assert_eq!(read[1].file, "journal.toml#1");
    }

    /// Анти-вакуумные виды доказательства (работа w-evidence-kinds): каждый вид
    /// несёт предмет, событие landed хранит их плоскими полями и читает прежние
    /// события без правки.
    #[test]
    fn landed_carries_anti_vacuous_proofs() {
        let landed = Kind::Landed {
            commit: TREE.into(),
            tree: TREE.into(),
            evidence: Evidence::Gate,
            proofs: vec![
                Proof::RedBefore("tests::refused_before_the_fix".to_owned()),
                Proof::MutationProof("gate step tests".to_owned()),
                Proof::AntiVacuum("27 attacks found a subject".to_owned()),
            ],
            executor: None,
        };
        let written = Event::new(
            Subject::Work("w-022".to_owned()),
            "2026-09-11T03:15:00Z".to_owned(),
            landed.clone(),
        );
        let text = written.to_text();
        assert!(
            text.contains("red_before = \"tests::refused_before_the_fix\""),
            "{text}"
        );
        assert!(
            text.contains("mutation_proof = \"gate step tests\""),
            "{text}"
        );
        assert!(
            text.contains("anti_vacuum = \"27 attacks found a subject\""),
            "{text}"
        );
        let read = event(&written.file, &text).unwrap();
        assert_eq!(read, written);
    }

    /// Вид доказательства без предмета невыразим: пустое значение отвергается
    /// с именем поля, а не превращается молча в отсутствие вида.
    #[test]
    fn proof_without_a_subject_is_refused() {
        let text = "event = \"landed\"\nwork = \"w-022\"\nat = \"2026-09-11T03:15:00Z\"\ncommit = \"0123456789abcdef0123456789abcdef01234567\"\ntree = \"0123456789abcdef0123456789abcdef01234567\"\nred_before = \"\"\n";
        let error = event("w-022/20260911T031500Z-landed.toml", text).unwrap_err();
        assert!(error.contains("red_before"), "{error}");
    }

    /// Прежние события без видов доказательства читаются без правки: поля
    /// доказательства отсутствуют, и это не ошибка.
    #[test]
    fn previous_landed_without_proofs_reads_unchanged() {
        let text = "event = \"landed\"\nwork = \"w-022\"\nat = \"2026-09-11T03:15:00Z\"\ncommit = \"0123456789abcdef0123456789abcdef01234567\"\ntree = \"0123456789abcdef0123456789abcdef01234567\"\nevidence = \"history\"\n";
        let read = event("w-022/20260911T031500Z-landed.toml", text).unwrap();
        assert_eq!(
            read.kind,
            Kind::Landed {
                commit: TREE.into(),
                tree: TREE.into(),
                evidence: Evidence::History,
                proofs: Vec::new(),
                executor: None,
            }
        );
        assert_eq!(read.to_text(), text);
    }

    /// Приземление в своём коммите (ADR-2026-063): `commit = "self"` читается
    /// и пишется как есть, но только с доказательством калитки.
    #[test]
    fn self_landed_round_trips_and_demands_the_gate_evidence() {
        let landed = Kind::Landed {
            commit: SELF_COMMIT.into(),
            tree: TREE.into(),
            evidence: Evidence::Gate,
            proofs: Vec::new(),
            executor: None,
        };
        let written = Event::new(
            Subject::Work("w-022".to_owned()),
            "2026-09-11T03:15:00Z".to_owned(),
            landed.clone(),
        );
        let text = written.to_text();
        assert!(text.contains("commit = \"self\""), "{text}");
        let read = event(&written.file, &text).unwrap();
        assert!(read.kind.is_self_landed());
        assert_eq!(read, written);

        let history = format!("{text}evidence = \"history\"\n");
        let error = event(&written.file, &history).unwrap_err();
        assert!(
            error.contains("self only with the gate evidence"),
            "{error}"
        );
        assert!(!Kind::Started.is_self_landed());
    }
    /// Профиль исполнителя (работа w-landing-executor): gate и landed несут
    /// его плоским полем и читают его обратно; прежние события без поля
    /// читаются без правки; пустой или составной профиль отвергается.
    #[test]
    fn executor_round_trips_and_stays_optional() {
        let at = "2026-09-11T03:15:00Z".to_owned();
        for kind in [
            Kind::Gate {
                gate: "commit".into(),
                tree: TREE.into(),
                verdict: GateVerdict::Prose("GATE OK".into()),
                executor: Some("a-x".into()),
            },
            Kind::Landed {
                commit: TREE.into(),
                tree: TREE.into(),
                evidence: Evidence::Gate,
                proofs: Vec::new(),
                executor: Some("a-x".into()),
            },
        ] {
            let written = Event::new(Subject::Work("w-022".to_owned()), at.clone(), kind);
            let text = written.to_text();
            assert!(text.ends_with("executor = \"a-x\"\n"), "{text}");
            assert_eq!(event(&written.file, &text).unwrap(), written);
        }
        let old = "event = \"landed\"\nwork = \"w-022\"\nat = \"2026-09-11T03:15:00Z\"\ncommit = \"0123456789abcdef0123456789abcdef01234567\"\ntree = \"0123456789abcdef0123456789abcdef01234567\"\n";
        let file = "w-022/20260911T031500Z-landed.toml";
        assert!(matches!(
            event(file, old).unwrap().kind,
            Kind::Landed { executor: None, .. }
        ));
        for bad in ["executor = \"\"\n", "executor = \"a x\"\n"] {
            let error = event(file, &format!("{old}{bad}")).unwrap_err();
            assert!(error.contains("executor"), "{bad}: {error}");
        }
    }
}
