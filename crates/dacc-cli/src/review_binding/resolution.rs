//! Снятие ограничения самой посадкой (работа w-divergence-landing, ADR-2026-078).
//!
//! Решение. Работа Divergence снимает ограничение, которое объявляет её происхождение, тем же
//! коммитом, который её приземляет: коммит с `Resolved(w)` до посадки хук отказывает
//! (`ResolvedByUnlandedWork`), поэтому проверка, которая читала коммит содержания, не может назвать
//! коммит со снятием. Прощается ровно одна запись: `<doc>/limitation/<l-slug>.rs`, где `l-slug` —
//! ограничение `WorkOrigin::Divergence { limitation }` приземляемой работы. Работа Defect и прочие
//! происхождения ничего не прощают: Defect ограничения не объявляет, у неё `Live` после посадки
//! согласован, а снятие `Resolved(w)` идёт отдельным коммитом после посадки; привязку Defect к
//! записи не проверяет никто, и прощение сняло бы без проверки любое число записей.
//!
//! Различие этой записи не обесценивает проверку, если выполнено всё сразу:
//!
//! 1. статус записи в приземляемом коммите — `Resolved(w)`, `w` — приземляемая работа;
//! 2. статус в проверенном коммите — `Live`;
//! 3. поля макроса записи, кроме `status`, в обоих коммитах те же.
//!
//! Сравниваются именно поля макроса (кроме `status`) и форма статуса. Не сравниваются комментарии
//! (разбор полей их отбрасывает) и элементы файла вне полей макроса, например `use`, который
//! добавляет статус, или `const`: подложить такой элемент можно только умышленно, остальное режут
//! скан записей, правило имени файла, сверка класса статуса и clippy. Любое другое отличие полей,
//! статуса или файла остаётся расхождением. Статус читает разбор скана
//! ([`dacc_scan::limitation_form`]), поля — его же разбор записей ([`dacc_scan::record_text`]):
//! второго разбора нет.

use crate::git::{self, Repo};
use dacc_scan::limitation_form::{limitation_status_form, StatusForm};
use dacc_scan::record_text::record_fields;

/// Запись `path` приземляемого коммита отличается от записи проверенного коммита только тем, что
/// живое ограничение стало снятым работой `work`. Какая запись допустима, решает вызывающий.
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
    forgiven(&before, &after, work)
}

/// Тексты записи до (`before`) и после (`after`) отличаются только снятием работой `work`.
fn forgiven(before: &str, after: &str, work: &str) -> bool {
    limitation_status_form(after) == Some(StatusForm::Resolved(work.to_owned()))
        && limitation_status_form(before) == Some(StatusForm::Live)
        && fields_but_status(before) == fields_but_status(after)
}

/// Поля записи, кроме `status`.
fn fields_but_status(text: &str) -> Vec<(String, String)> {
    let mut fields = record_fields(text);
    fields.retain(|(name, _)| name != "status");
    fields
}

#[cfg(test)]
mod tests {
    use super::forgiven;

    /// Честная запись: живое ограничение без секции `status` и без импорта `LimitationStatus`
    /// (как doc/limitation/l-status-read-from-text.rs) получает импорт и `; status: Resolved`.
    const LIVE: &str = "use dacc_core::NonEmptyStr;\n\ndacc_work::limitation!(\"l-x\",\n    title: NonEmptyStr::new(\"T\"),\n    violated: NonEmptyStr::new(\n        \"V\"\n    ),\n);\n";
    const RESOLVED: &str = "use dacc_core::NonEmptyStr;\nuse dacc_work::LimitationStatus;\n\ndacc_work::limitation!(\"l-x\",\n    title: NonEmptyStr::new(\"T\"),\n    violated: NonEmptyStr::new(\n        \"V\"\n    );\n    status: LimitationStatus::Resolved(crate::work::w_x)\n);\n";

    #[test]
    fn an_honest_resolution_is_forgiven() {
        assert!(forgiven(LIVE, RESOLVED, "w-x"));
    }

    /// Рядом не прощается: заголовок тоже сменился, статус называет чужую работу, прежний статус
    /// не `Live`, статус остался живым.
    #[test]
    fn anything_beyond_the_status_of_the_record_is_not() {
        let retitled = RESOLVED.replace("\"T\"", "\"Other\"");
        assert!(!forgiven(LIVE, &retitled, "w-x"));
        assert!(!forgiven(LIVE, RESOLVED, "w-y"));
        let accepted = LIVE.replace(
            "    ),\n);",
            "    );\n    status: LimitationStatus::Accepted(NonEmptyStr::new(\"r\"))\n);",
        );
        assert!(!forgiven(&accepted, RESOLVED, "w-x"));
        assert!(!forgiven(LIVE, LIVE, "w-x"));
    }

    /// Граница: комментарий не сравнивается.
    #[test]
    fn a_comment_is_not_compared() {
        let commented =
            RESOLVED.replace("dacc_work::limitation!", "// note\ndacc_work::limitation!");
        assert!(forgiven(LIVE, &commented, "w-x"));
    }
}
