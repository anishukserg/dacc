//! Допуск исполнителя (срез s-executor-admission): профиль из записи
//! каталога `admission/` сверяется с радиусом места из активных работ.
//! Идентичность объявляет сам исполнитель: запись не аттестует, кто
//! действительно исполнил, — допуск сверяет права, а не подпись.

use super::form::{json_string, quoted_strings, xml_string};
use super::{records, Work};
use crate::record;
use std::path::Path;

/// Вердикт допуска: профиль, идентичность, требуемое право, разрешение и
/// причина — с причиной и в отказе.
pub(super) struct Admission {
    pub(super) declared: bool,
    pub(super) profile: String,
    pub(super) identity: String,
    pub(super) required: &'static str,
    pub(super) allowed: bool,
    pub(super) reason: String,
}

/// Допуск исполнителя к месту: радиус места — максимум радиуса активных
/// работ, право берётся из профиля. Место без активных работ радиуса не
/// требует; незаявленный профиль допуска не получает — допуск не берётся
/// пожеланием.
pub(super) fn verdict(doc: &Path, works: &[Work]) -> Admission {
    let Some(profile) = std::env::var_os("DACC_EXECUTOR") else {
        return Admission {
            declared: false,
            profile: String::new(),
            identity: String::new(),
            required: "authorship",
            allowed: false,
            reason: "no executor profile declared: set DACC_EXECUTOR to an admission record"
                .to_owned(),
        };
    };
    let profile = profile.to_string_lossy().into_owned();
    let mut record_text = None;
    for (id, text) in records(&doc.join("admission")) {
        if id == profile {
            record_text = Some(text);
        }
    }
    let Some(text) = record_text else {
        let reason = format!("no admission record for the declared profile {profile}");
        return Admission {
            declared: false,
            profile,
            identity: String::new(),
            required: "authorship",
            allowed: false,
            reason,
        };
    };
    let identity_text = record::field_text(&text, "identity").unwrap_or_default();
    let names = quoted_strings(&identity_text);
    let identity = if identity_text.contains("Identity::Agent") {
        format!(
            "agent {} ({})",
            names.first().map(String::as_str).unwrap_or("?"),
            names.get(1).map(String::as_str).unwrap_or("?")
        )
    } else {
        format!("human {}", names.first().map(String::as_str).unwrap_or("?"))
    };
    let rights = record::field_text(&text, "rights").unwrap_or_default();
    let authorship = flag(&rights, "authorship");
    let irreversible = flag(&rights, "irreversible");

    let rank = |radius: &str| match radius {
        "irreversible" => 3,
        "persistent" => 2,
        "crate" => 1,
        _ => 0,
    };
    let place_radius = works
        .iter()
        .filter(|work| matches!(work.state.as_str(), "planned" | "started"))
        .filter_map(|work| work.radius.as_deref())
        .max_by_key(|radius| rank(radius));
    let Some(radius) = place_radius else {
        return Admission {
            declared: true,
            profile,
            identity,
            required: "authorship",
            allowed: true,
            reason: "no active work sets a radius at this place".to_owned(),
        };
    };
    if rank(radius) >= 2 {
        let required = "irreversible execution";
        Admission {
            declared: true,
            allowed: irreversible,
            profile,
            identity,
            required,
            reason: if irreversible {
                format!("place radius {radius} is within the irreversible execution right")
            } else {
                format!(
                    "place radius {radius} requires the irreversible execution right, which the profile does not hold"
                )
            },
        }
    } else {
        let required = "authorship";
        Admission {
            declared: true,
            allowed: authorship,
            profile,
            identity,
            required,
            reason: if authorship {
                format!("place radius {radius} is within the authorship right")
            } else {
                format!(
                    "place radius {radius} requires the authorship right, which the profile does not hold"
                )
            },
        }
    }
}

/// Право в записи `rights: Rights { … }`.
fn flag(rights: &str, name: &str) -> bool {
    rights.contains(&format!("{name}: true"))
}

/// Строка допуска в текстовом ответе: вердикт и причина.
pub(super) fn text_line(admission: &Admission) -> String {
    let verdict = if admission.allowed {
        "allowed"
    } else {
        "refused"
    };
    format!("admission: {verdict} — {}\n", admission.reason)
}

/// Фрагмент допуска в json.
pub(super) fn json_fragment(admission: &Admission) -> String {
    format!(
        ", \"admission\": {{\"declared\": {}, \"profile\": {}, \"identity\": {}, \"required\": {}, \"allowed\": {}, \"reason\": {}}}",
        admission.declared,
        json_string(&admission.profile),
        json_string(&admission.identity),
        json_string(admission.required),
        admission.allowed,
        json_string(&admission.reason)
    )
}

/// Фрагмент допуска в xml.
pub(super) fn xml_fragment(admission: &Admission) -> String {
    format!(
        "  <admission declared=\"{}\" allowed=\"{}\" required=\"{}\" profile=\"{}\" identity=\"{}\">{}</admission>\n",
        admission.declared,
        admission.allowed,
        xml_string(admission.required),
        xml_string(&admission.profile),
        xml_string(&admission.identity),
        xml_string(&admission.reason)
    )
}
