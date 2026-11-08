//! Расширение прав профиля допуска — ручка ослабления (ADR-2026-061,
//! работа w-admission-loosen). Профиль не выдаёт себе право обычным коммитом:
//! право записи `admission!`, ставшее true, и новый профиль с правом названы
//! ручками, по одной на право.

use super::Sides;
use crate::config::Config;
use crate::rights::held;

/// Ручка выдачи права: профиль, право и файл записи.
fn knob(profile: &str, right: &str, path: &str) -> String {
    format!("admission {profile}: {right} granted ({path})")
}

/// Профиль и право ручки выдачи ([`knob`]); `None` — ручка другая.
pub(super) fn granted(knob: &str) -> Option<(String, String)> {
    let (profile, rest) = knob.strip_prefix("admission ")?.split_once(": ")?;
    let (right, _) = rest.split_once(" granted (")?;
    Some((profile.to_owned(), right.to_owned()))
}

/// Права, выданные коммитом сверх родителя: профиль — по файлу записи в
/// каталоге `admission/` настройки; новая запись сравнивается с пустой.
pub(super) fn knobs(sides: &Sides, config: &Config, changed: &[String]) -> Vec<String> {
    let prefix = format!("{}/admission/", config.doc);
    let mut out = Vec::new();
    for path in changed {
        let Some(file) = path.strip_prefix(&prefix) else {
            continue;
        };
        let Some(profile) = file.strip_suffix(".rs").filter(|name| !name.contains('/')) else {
            continue;
        };
        let Some(after) = sides.after(path) else {
            continue;
        };
        let before = sides
            .before(path)
            .map(|text| held(&text))
            .unwrap_or_default();
        for right in held(&after) {
            if !before.contains(&right) {
                out.push(knob(profile, right, path));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ручка выдачи читается обратно в профиль и право; чужая ручка — нет.
    #[test]
    fn a_grant_knob_is_read_back_into_its_profile_and_right() {
        let text = knob("a-boris", "loosen", "doc/admission/a-boris.rs");
        assert_eq!(
            granted(&text),
            Some(("a-boris".to_owned(), "loosen".to_owned()))
        );
        assert_eq!(granted("admission_approved_through moved (none → a)"), None);
        assert_eq!(granted("dacc.allow entry added: x"), None);
    }
}
