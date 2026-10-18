//! Разбор полей события из записи журнала: строгая проверка ключей и значений
//! каждого вида (вынесено из `event`, чтобы файл не рос за предел формы).

use crate::event::{Evidence, GateVerdict, Kind, Proof, Subject, SELF_COMMIT};
use crate::format::Record;
use crate::time;

/// Поля события из записи: (subject, at, kind). Имя файла не участвует — его
/// сверяет `from_record`, а `from_entry` событий одной записи не сверяет.
pub(crate) fn parse_fields(record: &Record) -> Result<(Subject, String, Kind, bool), String> {
    let name = record.get("event").ok_or("no event field")?;
    let (subject_key, own): (&str, &[&str]) = match name {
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
        "started" => Kind::Started {
            executor: executor()?,
        },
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

fn is_hash(text: &str) -> bool {
    matches!(text.len(), 40 | 64)
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
