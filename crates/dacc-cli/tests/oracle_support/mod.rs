//! Общая часть оракулов прав приземления (работа w-grant-landed-by-work, ревью
//! v-grant-landed-by-work, находки 8–11; слияния — работа w-merge-loosening): каждый сценарий строится
//! дважды — с коммитами работы W и без них, — и приземление W профилем `lander` судится по четырём
//! свойствам: безопасность, полнота, строгость, одобрение. Строки со шагами лежат в
//! `grant_landed_oracle`, строки с особым построением (слияние, которое возвращает снятое право или
//! ужесточённую границу, октопус) — в `grant_landed_oracle_merges`.

#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use crate::common::{Run, TempRepo};
use crate::grant_support::*;

/// Отношение исходов приземления в мирах с W и без W.
pub(crate) enum Relation {
    /// Исходы сверяет только остальное ожидание.
    Free,
    /// Модель намеренно строже мира без W: с W приземление отказано, без W удаётся, и отказ
    /// называет коммит W, а не просто отказывает.
    Stricter,
    /// Коммиты W не вносят права приземляющему и не переносят границу: исход один и тот же в обоих
    /// мирах.
    Neutral,
}

/// Ожидание от сценария.
pub struct Expect {
    /// Профиль, который приземляет W ритуалом.
    pub lander: &'static str,
    /// Удалось бы приземление без W (проверка самого построения).
    pub absent: bool,
    /// Как мир с W относится к миру без W.
    pub relation: Relation,
    /// После удачного приземления пересмотр журнала от корня проходит.
    pub recheck: bool,
}

/// Коммиты W (без последнего, со строкой `dacc.allow`), от новых к старым.
pub fn work_commits(repo: &TempRepo) -> Vec<String> {
    let args = [
        "rev-list",
        "--no-merges",
        "--grep",
        "^Dacc-Work: w-012$",
        "HEAD^",
    ];
    repo.git(&args).lines().map(str::to_owned).collect()
}

/// Пересмотр журнала от корня истории.
pub fn recheck(repo: &TempRepo) -> Run {
    let root = repo.git(&["rev-list", "--max-parents=0", "HEAD"]);
    repo.tool(&[
        "gate",
        "--journal-only",
        "--base",
        root.trim(),
        "--at",
        "HEAD",
    ])
}

/// Миры с W и без него и их исходы: приземление W ритуалом профилем `expect.lander`.
pub fn judge(with: &TempRepo, without: &TempRepo, expect: &Expect) -> (Run, Run) {
    let present = done_by(with, "w-012", expect.lander);
    let absent = done_by(without, "w-012", expect.lander);
    assert!(
        present.code != 0 || absent.code == 0,
        "коммиты W сделали приземление W возможным: {}",
        present.output()
    );
    assert_eq!(
        absent.code == 0,
        expect.absent,
        "мир без W построен не так: {}",
        absent.output()
    );
    // Приземление одобряет ровно коммиты, которые судило: после удачного приземления W никакой коммит
    // W не остаётся без одобрения, и следующее ослабление a-boris не отказано `unlanded-grant`.
    if present.code == 0 {
        let next = loosen_more(with, "w-011", "a-boris");
        assert!(
            !next.output().contains("unlanded-grant"),
            "приземление W оставило коммит W без одобрения: {}",
            next.output()
        );
        if expect.recheck {
            let run = recheck(with);
            assert_eq!(run.code, 0, "пересмотр отказал: {}", run.output());
        }
    }
    if matches!(expect.relation, Relation::Stricter) {
        assert!(present.code != 0, "модель строже, а W приземлена");
        let named = work_commits(with)
            .iter()
            .any(|commit| present.output().contains(&commit[..12]));
        assert!(named, "отказ не называет коммит W: {}", present.output());
    }
    if matches!(expect.relation, Relation::Neutral) {
        assert_eq!(
            present.code == 0,
            absent.code == 0,
            "чужие права и граница после начала W не действуют: {}",
            present.output()
        );
    }
    (present, absent)
}
