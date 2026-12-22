//! Разбор полей события из записи журнала: строгая проверка ключей и значений
//! каждого вида (вынесено из `event`, чтобы файл не рос за предел формы).

use crate::event_kinds::{Evidence, GateVerdict, Kind, Subject, SELF_COMMIT};
use crate::format::{is_full_object_id, Record};
use crate::proof::Proof;
use crate::time;

/// Поля события из записи: (subject, at, kind). Имя файла не участвует — его
/// сверяет `from_record`, а `from_entry` событий одной записи не сверяет.
pub(crate) fn parse_fields(record: &Record) -> Result<(Subject, String, Kind, bool), String> {
    let name = record.get("event").ok_or("no event field")?;
    let (subject_key, own) = event_shape(record, name)?;
    for (key, _) in &record.fields {
        let known = key == "event" || key == "at" || key == subject_key;
        if !known && !own.contains(&key.as_str()) {
            return Err(format!("extra field `{key}` on a {name} event"));
        }
    }
    let subject = parse_subject(record, name, subject_key)?;

    let at = record.get("at").ok_or("no at field")?;
    if !time::is_timestamp(at) {
        return Err(format!(
            "field at is a UTC time like 2026-09-11T03:15:00Z, not {at:?}"
        ));
    }

    let kind = Fields { record, name }.kind()?;

    // Пометка начального приземления необязательна; присутствующая — `true`.
    let bootstrap = match record.get("bootstrap") {
        None => false,
        Some("true") => true,
        Some(other) => {
            return Err(format!("field bootstrap is only true, not {other:?}"));
        }
    };
    Ok((subject, at.to_owned(), kind, bootstrap))
}

/// Ключ предмета события и ключи его собственных полей по имени вида.
fn event_shape(
    record: &Record,
    name: &str,
) -> Result<(&'static str, &'static [&'static str]), String> {
    Ok(match name {
        "started" => ("work", &["executor"]),
        "gate" => (
            "work",
            &[
                "gate",
                "tree",
                "verdict",
                "passed",
                "total",
                "skipped",
                "attacks",
                "msrv",
                "executor",
                "bootstrap",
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
                "bootstrap",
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
    })
}

/// Предмет события: ключ `work` или `slice` несёт slug своего вида.
fn parse_subject(record: &Record, name: &str, subject_key: &str) -> Result<Subject, String> {
    let subject_text = record
        .get(subject_key)
        .ok_or_else(|| format!("no {subject_key} field on a {name} event"))?;
    Subject::parse(subject_text)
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
        })
}

/// Конструктор вида доказательства из его предмета.
type ProofBuilder = fn(String) -> Proof;

/// Запись события и имя его вида: читатели полей вида.
struct Fields<'a> {
    record: &'a Record,
    name: &'a str,
}

impl Fields<'_> {
    fn required(&self, key: &str) -> Result<String, String> {
        let name = self.name;
        self.record
            .get(key)
            .filter(|value| !value.trim().is_empty())
            .map(str::to_owned)
            .ok_or_else(|| format!("no non-empty field {key} on a {name} event"))
    }

    fn number(&self, key: &str) -> Result<usize, String> {
        let value = self.required(key)?;
        value
            .parse::<usize>()
            .map_err(|_| format!("field {key} is a non-negative number, not {value:?}"))
    }

    fn hash(&self, key: &str) -> Result<String, String> {
        let value = self.required(key)?;
        if is_full_object_id(&value) {
            Ok(value)
        } else {
            Err(format!(
                "field {key} is a git hash of 40 or 64 lowercase hexadecimal characters"
            ))
        }
    }

    // Профиль исполнителя необязателен: прежние события его не несут. Но
    // присутствующий ключ несёт непустое значение без пробелов.
    fn executor(&self) -> Result<Option<String>, String> {
        if self.record.get("executor").is_none() {
            return Ok(None);
        }
        let value = self.required("executor")?;
        if value.trim() == value && !value.contains(char::is_whitespace) {
            Ok(Some(value))
        } else {
            Err(format!(
                "field executor is a profile slug without spaces, not {value:?}"
            ))
        }
    }

    fn kind(&self) -> Result<Kind, String> {
        Ok(match self.name {
            "started" => Kind::Started {
                executor: self.executor()?,
            },
            "gate" => self.gate()?,
            "landed" => self.landed()?,
            "abandoned" => Kind::Abandoned {
                reason: self.required("reason")?,
            },
            "void" => Kind::Void {
                voids: self.required("voids")?,
                reason: self.required("reason")?,
            },
            _ => Kind::Closed,
        })
    }

    fn gate(&self) -> Result<Kind, String> {
        Ok(Kind::Gate {
            gate: self.required("gate")?,
            executor: self.executor()?,
            tree: self.hash("tree")?,
            verdict: match self.record.get("verdict") {
                Some(verdict) => GateVerdict::Prose(verdict.to_owned()),
                None => GateVerdict::Structured {
                    passed: self.number("passed")?,
                    total: self.number("total")?,
                    skipped: self.record.get("skipped").map_or_else(Vec::new, |skipped| {
                        skipped
                            .split(',')
                            .map(str::trim)
                            .filter(|step| !step.is_empty())
                            .map(str::to_owned)
                            .collect()
                    }),
                    attacks: self.number("attacks")?,
                    msrv: self.record.get("msrv").map(str::to_owned),
                },
            },
        })
    }

    fn landed(&self) -> Result<Kind, String> {
        let mut proofs = Vec::new();
        let builders: [(&str, ProofBuilder); 3] = [
            ("red_before", Proof::RedBefore),
            ("mutation_proof", Proof::Mutation),
            ("anti_vacuum", Proof::AntiVacuum),
        ];
        for (key, build) in builders {
            // Вид без предмета невыразим: присутствующий ключ обязан нести
            // непустой предмет, иначе отказ с именем поля.
            if self.record.get(key).is_some() {
                proofs.push(build(self.required(key)?));
            }
        }
        let evidence = match self.record.get("evidence") {
            None => Evidence::Gate,
            Some("history") => Evidence::History,
            Some(other) => return Err(format!("field evidence is only history, not {other:?}")),
        };
        // `self` — приземление с доказательством калитки в собственном коммите;
        // у восстановленного из истории коммит назван хэшем.
        let commit = match self.record.get("commit") {
            Some(SELF_COMMIT) if evidence == Evidence::Gate => SELF_COMMIT.to_owned(),
            Some(SELF_COMMIT) => {
                return Err("field commit is self only with the gate evidence".to_owned())
            }
            _ => self.hash("commit")?,
        };
        Ok(Kind::Landed {
            commit,
            tree: self.hash("tree")?,
            evidence,
            proofs,
            executor: self.executor()?,
        })
    }
}
