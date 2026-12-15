//! Атрибут слияния не возвращает снятое право (работа w-merge-loosening, находка 1 ревью
//! v-merge-loosening, проба b1). Держатель выдаёт a-boris право loosen и на основной снимает его;
//! сторона, ответвлённая до снятия, кладёт `.gitattributes` со строкой `doc/admission/*.rs
//! merge=union` и правит ту же строку записи. git сливает запись чисто, в записи остаются обе строки
//! `rights`, первая со стороны, с `loosen: true`. Пока опорное дерево читало атрибут из выгрузки,
//! оно совпадало со слиянием, и слияние не давало ручки: право возвращалось без трейлера и без
//! приземления держателем, и a-boris приземлял ослабление. Теперь слияние судится как слияние,
//! разрешённое в сторону без атрибута (конфликт, запись стороны): выдача слияния, которую
//! приземляет держатель. Контроль — то же без атрибута.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 2 места на 2026-12-15")]

mod common;
mod done_support;
mod grant_support;
mod independence_support;
mod recheck_support;
mod work_support;

use common::{Run, TempRepo};
use done_support::head;
use grant_support::*;

/// Держатель приземляет a-boris loosen (w-013) и снимает его на основной (w-016); сторона, ответвлённая
/// до снятия, снимает irreversible в той же строке записи (ужесточение: ручки нет) и вливает
/// основную; `union` кладёт на стороне атрибут слияния. Слияние несёт трейлер работы `work`.
/// Возвращает репозиторий и слияние.
fn revived(name: &str, union: bool, work: &str) -> (TempRepo, String) {
    let repo = repo(name);
    work_support::assert_ok(&land_grant_with_paths(&repo, "w-013", "a-boris", "loosen"));
    let fork = head(&repo);
    let main = branch(&repo);
    work_support::assert_ok(&land_revocation_with_paths(
        &repo, "w-016", "a-boris", "loosen",
    ));
    repo.git(&["checkout", "-q", "-b", "side", &fork]);
    if union {
        repo.write(".gitattributes", "doc/admission/*.rs merge=union\n");
    }
    set_right_to(&repo, "a-boris", "irreversible", false);
    commit_all(&repo, "[CHORE](cli): запись", work, false);
    let code = repo.git_code(&["merge", "-q", "--no-ff", "--no-commit", &main]);
    if union {
        assert_eq!(code, 0, "контроль: git слил запись по атрибуту");
        let record = repo.git(&["show", &format!(":{ADMISSION}")]);
        assert!(
            record.contains("loosen: true") && record.contains("loosen: false"),
            "обе строки rights: {record}"
        );
    } else {
        assert_eq!(code, 1, "контроль: без атрибута конфликт");
        repo.git(&["checkout", "--ours", "--", ADMISSION]);
    }
    let merge = conclude_merge(&repo, work);
    (repo, merge)
}

/// Слияние отказано диапазонной проверкой как выдача права без причины.
fn assert_unstated_grant(repo: &TempRepo, merge: &str) {
    let range = format!("{merge}^1..{merge}");
    let run = repo.tool(&["msg-check", "--range", &range]);
    assert_eq!(run.code, 1, "{}", run.output());
    let out = run.output();
    assert!(out.contains("loosening-unstated"), "{out}");
    assert!(out.contains("admission a-boris: loosen granted"), "{out}");
}

/// В союзной записи две строки `rights`: обычный коммит убирает повтор основной ветви.
fn drop_main_line(repo: &TempRepo) {
    let text = std::fs::read_to_string(repo.path(ADMISSION)).expect("запись");
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| !line.contains("irreversible: true, loosen: false"))
        .collect();
    repo.write(ADMISSION, &(kept.join("\n") + "\n"));
    commit_all(repo, "[CHORE](cli): повтор снят", "w-001", false);
}

/// Слияние чужой работы вернуло право: a-boris не приземляет ослабление, пока слияние не приземлил
/// держатель. С атрибутом и без него отказ один и называет слияние.
#[test]
fn a_union_attribute_does_not_bring_back_a_revoked_right() {
    for union in [false, true] {
        let (repo, merge) = revived(&format!("mag-grant-{union}"), union, "w-001");
        assert_unstated_grant(&repo, &merge);
        if union {
            drop_main_line(&repo);
        }
        let run = loosen_done(&repo, "w-011", "a-boris");
        assert_ne!(run.code, 0, "union={union}: {}", run.output());
        assert!(run.stdout.contains("unlanded-grant"), "{}", run.output());
        assert!(run.stdout.contains(&merge[..12]), "{}", run.output());
        assert!(run.stdout.contains("merge commit"), "{}", run.output());
    }
}

/// Слияние принадлежит работе W: a-boris, чьё право слияние вернуло, не приземляет W, и отказ говорит,
/// что право выдано коммитом самой работы.
#[test]
fn a_union_attribute_does_not_let_the_profile_land_the_work_that_returned_its_right() {
    for union in [false, true] {
        let (repo, merge) = revived(&format!("mag-own-{union}"), union, "w-012");
        assert_unstated_grant(&repo, &merge);
        allow_commit(&repo, "w-012");
        let run: Run = done_by(&repo, "w-012", "a-boris");
        assert_ne!(run.code, 0, "union={union}: {}", run.output());
        assert!(run.stdout.contains("loosen-denied"), "{}", run.output());
        assert!(run.stdout.contains(&merge[..12]), "{}", run.output());
    }
}
