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
pub(crate) struct Admission {
    pub(crate) declared: bool,
    pub(crate) profile: String,
    pub(crate) identity: String,
    pub(crate) required: &'static str,
    pub(crate) allowed: bool,
    pub(crate) reason: String,
}

/// Допуск выдачи работы (гипотеза H3, решение 52): радиус самой работы
/// сверяется с правами профиля тем же вердиктом, что и место в where.
/// Незаявленный профиль допуска не получает — допуск не берётся пожеланием.
pub(crate) fn handout(doc: &Path, radius: Option<&str>) -> Admission {
    let work = Work {
        id: String::new(),
        title: String::new(),
        slice: None,
        taxon: None,
        radius: radius.map(str::to_owned),
        state: "planned".to_owned(),
    };
    let mut admission = verdict(doc, &[work]);
    if !admission.declared {
        admission.required = required_right(radius);
    }
    admission
}

/// Право, которого требует радиус: постоянные и необратимые изменения —
/// право необратимого исполнения.
fn required_right(radius: Option<&str>) -> &'static str {
    match radius {
        Some("persistent" | "irreversible") => "irreversible execution",
        _ => "authorship",
    }
}

/// Допуск приземления (работа w-landing-right-enforced): право `landing`
/// профиля исполнителя — отдельное право, не сводимое к авторству или
/// необратимому исполнению. Незаявленный профиль приземлять не может.
pub(crate) fn landing(doc: &Path) -> Admission {
    right(doc, "landing")
}

/// Допуск по праву записи профиля исполнителя (работа w-loosen-right): право
/// `name` в `rights` — `landing` или `loosen`. Незаявленный профиль не
/// получает ни одного.
pub(crate) fn right(doc: &Path, name: &'static str) -> Admission {
    let Some(profile) = std::env::var_os("DACC_EXECUTOR") else {
        return Admission {
            declared: false,
            profile: String::new(),
            identity: String::new(),
            required: name,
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
            required: name,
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
    let held = flag(&rights, name);
    Admission {
        declared: true,
        profile,
        identity,
        required: name,
        allowed: held,
        reason: if held {
            format!("the profile holds the {name} right")
        } else {
            format!("the profile does not hold the {name} right")
        },
    }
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
