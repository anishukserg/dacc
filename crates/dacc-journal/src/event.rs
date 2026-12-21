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

use crate::event_parse::parse_fields;
use crate::format::{self, Record};
pub use crate::proof::Proof;

/// Предмет события: единица работы, срез или обязательство, адресуемый slug.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Subject {
    /// Единица работы, slug вида `w-fix-gitignore`.
    Work(String),
    /// Срез, slug вида `s-versioning`.
    Slice(String),
    /// Обязательство (решение 35). Событий у обязательства нет: погашение —
    /// приземлённая работа, а не событие журнала. Ось нужна для свёртки.
    Obligation(String),
}

impl Subject {
    /// Идентификатор в плане: `w-fix-gitignore`, `s-versioning` или `o-fix-x`.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::Work(slug) | Self::Slice(slug) | Self::Obligation(slug) => slug,
        }
    }

    /// Разбирает `w-fix-gitignore`, `s-versioning` или `o-fix-x`.
    #[must_use]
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
        /// Число пройденных шагов калитки.
        passed: usize,
        /// Общее число шагов калитки.
        total: usize,
        /// Имена пропущенных шагов.
        skipped: Vec<String>,
        /// Число пройденных атак.
        attacks: usize,
        /// Минимальный тулчейн полного яруса.
        msrv: Option<String>,
    },
}

/// Вид события и его поля.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// Работа начата.
    Started {
        /// Профиль исполнителя, начавшего работу, — автор работы для проверки
        /// независимости при приземлении (w-land-independence). Прежние
        /// события его не несут.
        executor: Option<String>,
    },
    /// Калитка проверила дерево.
    Gate {
        /// Имя яруса калитки.
        gate: String,
        /// Хэш проверенного дерева.
        tree: String,
        /// Вердикт калитки.
        verdict: GateVerdict,
        /// Профиль исполнителя (тезис 4 DACC.md). Прежние события его не
        /// несут, и это не ошибка; новые пишут его всегда.
        executor: Option<String>,
    },
    /// Работа приземлена.
    Landed {
        /// Хэш коммита приземления или [`SELF_COMMIT`].
        commit: String,
        /// Хэш дерева приземления.
        tree: String,
        /// Чем подтверждено приземление.
        evidence: Evidence,
        /// Анти-вакуумные виды доказательства в порядке ключей события.
        proofs: Vec<Proof>,
        /// Профиль исполнителя, приземлившего работу; прежние события его не
        /// несут.
        executor: Option<String>,
    },
    /// Работа снята.
    Abandoned {
        /// Причина снятия.
        reason: String,
    },
    /// Срез закрыт.
    Closed,
    /// Отмена события: позиция отменяемой записи и причина (ADR-2026-057).
    Void {
        /// Позиция отменяемой записи: `journal.toml#N`.
        voids: String,
        /// Причина отмены.
        reason: String,
    },
}

impl Kind {
    /// Приземление в одном коммите с содержанием: `commit = "self"`.
    #[must_use]
    pub fn is_self_landed(&self) -> bool {
        matches!(self, Self::Landed { commit, .. } if commit == SELF_COMMIT)
    }

    /// Имя вида в файле и в имени файла.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Started { .. } => "started",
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
    /// Предмет события.
    pub subject: Subject,
    /// Время в UTC, `ГГГГ-ММ-ДДTЧЧ:ММ:ССZ`.
    pub at: String,
    /// Вид события и его поля.
    pub kind: Kind,
    /// Событие начального приземления (w-admission-bootstrap): права читались
    /// из дерева самого коммита. Только у gate и landed; прежние события поля не
    /// несут, и это не ошибка. Признак лежит рядом с видом, а не в нём, чтобы
    /// не менять вид, который строят и читают другие крейты.
    pub bootstrap: bool,
}

impl Event {
    /// Новое событие с каноническим путём файла.
    #[must_use]
    pub fn new(subject: Subject, at: String, kind: Kind) -> Event {
        Event {
            file: relative_path(&subject, &at, &kind, 0),
            subject,
            at,
            kind,
            bootstrap: false,
        }
    }

    /// То же событие с пометкой начального приземления.
    #[must_use]
    pub fn bootstrapped(mut self) -> Event {
        self.bootstrap = true;
        self
    }

    /// Событие из разобранного файла. Поля проверяются строго: лишнее,
    /// недостающее или неверно записанное поле — ошибка с названием поля.
    ///
    /// # Errors
    ///
    /// Текст ошибки — причина отказа: поле отсутствует, лишнее или записано
    /// неверно, либо имя файла не соответствует предмету, времени и виду.
    pub fn from_record(file: &str, record: &Record) -> Result<Event, String> {
        let (subject, at, kind, bootstrap) = parse_fields(record)?;
        let event = Event {
            file: file.to_owned(),
            subject,
            at,
            kind,
            bootstrap,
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
    ///
    /// # Errors
    ///
    /// Текст ошибки — причина отказа: поле отсутствует, лишнее или записано
    /// неверно.
    pub fn from_entry(record: &Record, index: usize) -> Result<Event, String> {
        let (subject, at, kind, bootstrap) = parse_fields(record)?;
        Ok(Event {
            file: format!("{}{index}", crate::ENTRY_PREFIX),
            subject,
            at,
            kind,
            bootstrap,
        })
    }

    /// Текст файла события.
    #[must_use]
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
            Kind::Closed => {}
            Kind::Started { executor } => {
                if let Some(executor) = executor {
                    fields.push(("executor".to_owned(), executor.clone()));
                }
            }
            Kind::Gate {
                gate,
                tree,
                verdict,
                executor,
            } => {
                fields.push(("gate".to_owned(), gate.clone()));
                fields.push(("tree".to_owned(), tree.clone()));
                push_verdict(&mut fields, verdict);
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
                push_proofs(&mut fields, proofs);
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
        if self.bootstrap {
            fields.push(("bootstrap".to_owned(), "true".to_owned()));
        }
        format::render(&fields)
    }

    /// Текст события как таблицы `[[events]]` для одной записи журнала
    /// (решение 43): заголовок таблицы и плоские поля события.
    #[must_use]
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

/// Поля вердикта калитки в порядке файла события.
fn push_verdict(fields: &mut Vec<(String, String)>, verdict: &GateVerdict) {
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
}

/// Поля анти-вакуумных доказательств в порядке ключей события.
fn push_proofs(fields: &mut Vec<(String, String)>, proofs: &[Proof]) {
    for key in ["red_before", "mutation_proof", "anti_vacuum"] {
        if let Some(proof) = proofs.iter().find(|proof| proof.key() == key) {
            fields.push((key.to_owned(), proof.subject().to_owned()));
        }
    }
}

/// Путь файла события от каталога журнала; `attempt` больше нуля добавляет
/// суффикс для событий с одинаковым временем.
#[must_use]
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

#[cfg(test)]
mod tests {
    use super::*;

    const TREE: &str = "0123456789abcdef0123456789abcdef01234567";

    fn record(text: &str) -> Record {
        format::parse(text).unwrap()
    }

    fn event(file: &str, text: &str) -> Result<Event, String> {
        Event::from_record(file, &record(text))
    }

    #[test]
    fn every_kind_round_trips_through_its_file() {
        let at = "2026-09-11T03:15:00Z".to_owned();
        for (subject, kind) in [
            (
                Subject::Work("w-022".to_owned()),
                Kind::Started { executor: None },
            ),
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
            Event::new(
                Subject::Work("w-022".to_owned()),
                at,
                Kind::Started { executor: None }
            )
            .file,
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
        let structured_read = event("w-022/20260911T031500Z-gate.toml", structured).unwrap();
        assert_eq!(
            structured_read.kind,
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
        event("w-022/20260911T031500Z-started-2.toml", text).unwrap();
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
                Kind::Started { executor: None },
            ),
            Event::new(
                Subject::Work("w-022".to_owned()),
                "2026-09-11T03:15:01Z".to_owned(),
                landed.clone(),
            ),
        ];
        let text = events.iter().map(Event::to_table).collect::<String>();
        let records = format::parse_events(&text).expect("массив таблиц");
        let read: Vec<Event> = records
            .iter()
            .enumerate()
            .map(|(index, record)| Event::from_entry(record, index).expect("событие"))
            .collect();
        assert_eq!(read[0].kind, Kind::Started { executor: None });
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
                Proof::Mutation("gate step tests".to_owned()),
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
        assert!(!Kind::Started { executor: None }.is_self_landed());
    }
    /// Пометка начального приземления (работа w-admission-bootstrap): gate и
    /// landed пишут её плоским полем `bootstrap = "true"` и читают обратно;
    /// событие без поля читается как прежде; иное значение и пометка на другом
    /// виде отвергаются.
    #[test]
    fn bootstrap_round_trips_and_stays_optional() {
        let at = "2026-09-11T03:15:00Z".to_owned();
        let landed = Kind::Landed {
            commit: TREE.into(),
            tree: TREE.into(),
            evidence: Evidence::Gate,
            proofs: Vec::new(),
            executor: Some("a-x".into()),
        };
        let plain = Event::new(Subject::Work("w-022".to_owned()), at.clone(), landed);
        assert!(!plain.to_text().contains("bootstrap"));
        assert!(!event(&plain.file, &plain.to_text()).unwrap().bootstrap);
        let marked = plain.clone().bootstrapped();
        let text = marked.to_text();
        assert!(text.ends_with("bootstrap = \"true\"\n"), "{text}");
        assert_eq!(event(&marked.file, &text).unwrap(), marked);
        let gate = Event::new(
            Subject::Work("w-022".to_owned()),
            at.clone(),
            Kind::Gate {
                gate: "commit".into(),
                tree: TREE.into(),
                verdict: GateVerdict::Prose("GATE OK".into()),
                executor: None,
            },
        )
        .bootstrapped();
        assert_eq!(event(&gate.file, &gate.to_text()).unwrap(), gate);
        let wrong = text.replace("bootstrap = \"true\"", "bootstrap = \"yes\"");
        let error = event(&marked.file, &wrong).unwrap_err();
        assert!(error.contains("bootstrap"), "{error}");
        let started = Event::new(
            Subject::Work("w-022".to_owned()),
            at,
            Kind::Started { executor: None },
        );
        let extra = format!("{}bootstrap = \"true\"\n", started.to_text());
        assert!(event(&started.file, &extra)
            .unwrap_err()
            .contains("bootstrap"));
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
