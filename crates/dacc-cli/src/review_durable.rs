//! Долговечность привязки проверки (ADR-2026-079, работа
//! w-review-binding-durable). Коммит, названный в `reviewed:`, обязан лежать в
//! истории приземляемого коммита: достижим из его родителя. Иначе приземление
//! перепроверить на чистом клоне нечем: висячий коммит (`git stash create`,
//! снимок `review snapshot`) не предок ветки, ссылку снимка приземление снимает,
//! `git gc` собирает его через недели, а клон его не получает вовсе. Проверка до push (`push-check`)
//! и CI пересматривают приземления ровно этим правилом (`gate --journal-only`), и
//! приземление, которое чистый клон отвергает, нельзя было принимать.
//!
//! Родитель, а не сам коммит. Запись проверки читается из дерева родителя
//! приземляемого коммита ([`crate::land_independence`]), поэтому и названный ею
//! коммит — в истории до записи: проверка называет коммит содержания, потом
//! записывается, потом идёт приземляемый коммит. Для `work done` приземляемый
//! коммит — кандидат поверх HEAD, и его родитель — HEAD. Слияние судится по
//! первому родителю, как и чтение записей проверки.
//!
//! Порядок проверок привязки: коммит существует (`review-stale`), он в истории
//! (`review-not-durable`), деревья сходятся (`review-stale`). Перебазирование
//! меняет хэши, и проверка, названная до него, становится не-предком: после
//! перебазирования проверка называет новый коммит, дерево то же.

use crate::git::{self, Repo};

/// Лежит ли коммит `reviewed` (полный хэш) в истории приземляемого коммита
/// `landing`: достижим из `<landing>^`, сам родитель тоже считается.
pub(crate) fn in_history(repo: &Repo, reviewed: &str, landing: &str) -> bool {
    let parent = format!("{landing}^");
    git::succeeds(
        &repo.root,
        &["merge-base", "--is-ancestor", reviewed, &parent],
    )
}

/// Причина отказа `review-not-durable`: коммит назван так, как записан в проверке.
pub(crate) fn why(named: &str) -> String {
    format!(
        "reads commit {named}, which is not in the history of the landing commit (a review snapshot is not): commit the content, have the review name that commit — the tree is identical — and land after it"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code;
    use crate::review_binding::{refusal, Gap};

    /// Код отказа: `review-stale` серьёзнее `review-not-durable`, тот — серьёзнее
    /// `review-unbound`; текст называет причину каждой проверки.
    #[test]
    fn the_code_of_a_gap_ranks_between_stale_and_unbound() {
        let gaps = |items: Vec<Gap>| -> Vec<(String, Gap)> {
            items.into_iter().map(|g| ("v-x".to_owned(), g)).collect()
        };
        let unbound = || Gap::Unbound("names no commit".to_owned());
        let durable = || Gap::NotDurable(why("abc1234"));
        let stale = || Gap::Stale("differs".to_owned());
        let code_of = |items: Vec<Gap>| refusal("n", &gaps(items), &[]).0;
        assert_eq!(code_of(vec![durable()]), code::REVIEW_NOT_DURABLE);
        assert_eq!(
            code_of(vec![unbound(), durable()]),
            code::REVIEW_NOT_DURABLE
        );
        assert_eq!(code_of(vec![durable(), stale()]), code::REVIEW_STALE);
        let (_, text) = refusal("n", &gaps(vec![durable()]), &[]);
        assert!(text.contains("v-x: reads commit abc1234,"), "{text}");
    }

    #[test]
    fn the_reason_names_the_commit_and_the_way_out() {
        let text = why("abc1234");
        assert!(text.contains("reads commit abc1234,"), "{text}");
        assert!(text.contains("not in the history"), "{text}");
        assert!(text.contains("commit the content"), "{text}");
    }
}
