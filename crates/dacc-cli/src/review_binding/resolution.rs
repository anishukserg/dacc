//! Снятие ограничения самой посадкой (работа w-divergence-landing, ADR-2026-078).
//!
//! Решение. Работа Divergence снимает свою запись `limitation!` тем же коммитом, который её
//! приземляет: коммит с `Resolved(w)` до посадки хук отказывает (`ResolvedByUnlandedWork`), поэтому
//! проверка, которая читала коммит содержания, не может назвать коммит со снятием. Отличие записи
//! ограничения в приземляемом дереве от прочитанного проверяющим не обесценивает проверку, если
//! выполнено всё сразу:
//!
//! 1. запись — та, что снимает работа `w`: её статус в приземляемом коммите — `Resolved(w)`;
//! 2. поля записи, кроме `status`, в обоих коммитах те же;
//! 3. статус в проверенном коммите — `Live`.
//!
//! Любое другое отличие файла (заголовок, нарушенное обещание, статус, называющий чужую работу,
//! сломанная форма, новая или удалённая запись) остаётся расхождением. Каталог `limitation`
//! целиком не прощается: прощается одна запись и одно её поле. Статус читает разбор скана
//! ([`dacc_scan::limitation_form`]), поля — его же разбор записей ([`dacc_scan::record_text`]):
//! второго разбора нет.

use crate::git::{self, Repo};
use dacc_scan::limitation_form::{limitation_status_form, StatusForm};
use dacc_scan::record_text::record_fields;

/// Запись `path` приземляемого коммита отличается от записи проверенного коммита только тем, что
/// живое ограничение стало снятым работой `work`.
pub(super) fn only_resolved_by(
    repo: &Repo,
    reviewed: &str,
    landing: &str,
    path: &str,
    work: &str,
) -> bool {
    let (Some(after), Some(before)) = (
        git::read(&repo.root, &["show", &format!("{landing}:{path}")]),
        git::read(&repo.root, &["show", &format!("{reviewed}:{path}")]),
    ) else {
        return false;
    };
    limitation_status_form(&after) == Some(StatusForm::Resolved(work.to_owned()))
        && limitation_status_form(&before) == Some(StatusForm::Live)
        && fields_but_status(&before) == fields_but_status(&after)
}

/// Поля записи, кроме `status`.
fn fields_but_status(text: &str) -> Vec<(String, String)> {
    let mut fields = record_fields(text);
    fields.retain(|(name, _)| name != "status");
    fields
}

#[cfg(test)]
mod tests {
    use super::fields_but_status;

    /// Без `status` записи равны, когда равны остальные поля; иное название — расхождение.
    #[test]
    fn only_the_status_field_is_set_aside() {
        let live = "dacc::limitation!(\"l-x\",\n    title: NonEmptyStr::new(\"T\"),\n    violated: NonEmptyStr::new(\"v\")\n);\n";
        let resolved = "dacc::limitation!(\"l-x\",\n    title: NonEmptyStr::new(\"T\"),\n    violated: NonEmptyStr::new(\"v\");\n    status: LimitationStatus::Resolved(crate::work::w_x)\n);\n";
        let retitled = resolved.replace("\"T\"", "\"Other\"");
        assert_eq!(fields_but_status(live), fields_but_status(resolved));
        assert_ne!(fields_but_status(live), fields_but_status(&retitled));
    }
}
