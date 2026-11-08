//! Расширение прав профиля допуска — ручка ослабления (ADR-2026-061,
//! работа w-admission-loosen). Профиль не выдаёт себе право обычным коммитом:
//! право записи `admission!`, ставшее true, и новый профиль с правом названы
//! ручками, по одной на право.

use super::Sides;
use crate::config::Config;
use crate::rights::held;

/// Выдача права: профиль, право и файл записи. Код читает эти поля, а не разбирает текст ручки
/// обратно: имя профиля может содержать «: », и разбор по первому такому месту отдал бы другую
/// пару (находка 16 ревью v-grant-landed-by-work).
#[derive(Clone, Debug)]
pub(super) struct Grant {
    pub(super) profile: String,
    pub(super) right: &'static str,
    path: String,
}

impl Grant {
    /// Ручка для человека: `admission <профиль>: <право> granted (<файл записи>)`.
    pub(super) fn text(&self) -> String {
        format!(
            "admission {}: {} granted ({})",
            self.profile, self.right, self.path
        )
    }
}

/// Права, выданные коммитом сверх родителя: профиль — по файлу записи в
/// каталоге `admission/` настройки; новая запись сравнивается с пустой.
pub(super) fn knobs(sides: &Sides, config: &Config, changed: &[String]) -> Vec<Grant> {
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
                out.push(Grant {
                    profile: profile.to_owned(),
                    right,
                    path: path.clone(),
                });
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ручка называет профиль, право и файл записи; поля хранят имя профиля с «: » целиком.
    #[test]
    fn a_grant_keeps_its_profile_and_right_whatever_the_name() {
        let grant = Grant {
            profile: "a-boris: x".to_owned(),
            right: "loosen",
            path: "doc/admission/a-boris: x.rs".to_owned(),
        };
        assert_eq!(
            grant.text(),
            "admission a-boris: x: loosen granted (doc/admission/a-boris: x.rs)"
        );
        assert_eq!(
            (grant.profile.as_str(), grant.right),
            ("a-boris: x", "loosen")
        );
    }
}
