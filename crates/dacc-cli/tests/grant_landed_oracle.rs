//! Оракул прав приземления (работа w-grant-landed-by-work, ревью v-grant-landed-by-work,
//! находки 8–11). Принцип: права и граница при приземлении работы W читаются так, как если бы
//! коммитов W не было в истории. Что вносят коммиты W, не считается; что сделали другие работы
//! (приземлённые выдачи, снятия, ужесточения, переносы границы), остаётся.
//!
//! Каждый сценарий — последовательность шагов из набора (выдачи и переносы W и чужих работ), и
//! строится дважды из одного сценария: с коммитами W и без них (шаги W пропущены, остаётся только
//! содержимое W — строка `dacc.allow`, ради которой приземляющему нужен loosen). Приземляющий
//! (`a-boris`: право landing есть, loosen нет, или держатель `a-loosener`) приземляет W ритуалом
//! в обоих мирах. Наблюдаемое — удалось ли приземление: оно требует права loosen и отсутствия
//! неприземлённых выдач.
//!
//! - Безопасность: удалось с W — удалось и без W. Выдача W, снятые и возвращённые права и границы
//!   не делают приземление W возможным.
//! - Полнота: если коммиты W не вносят права приземляющему и не переносят границу, исход один и
//!   тот же в обоих мирах: чужие приземлённые выдачи и переносы после начала W действуют.
//! - Строгость: где модель намеренно строже мира без W (признак `stricter`), приземление с W
//!   отказано, без W удаётся, и отказ называет коммит W. Второй такой случай — право, которое W
//!   выдала, а другая приземлённая работа сняла и выдала заново (находка 18), — таблицей не
//!   выразить: в мире без W снимать нечего. Его закрывает тест
//!   `a_regrant_by_another_work_does_not_restore_the_pair_the_work_granted_itself` в
//!   grant_landed_by_ritual.
//! - Одобрение: после удачного приземления W следующее ослабление a-boris не отказано
//!   `unlanded-grant`: приземление одобряет ровно те коммиты, которые судило (слияния W тоже).
//!
//! Вариант `side` кладёт первый шаг W на боковую ветвь от коммита перед ним и вливает её в конце;
//! конфликт строки (граница) разрешён стороной основной ветви.
//!
//! Слияние, разрешённое в сторону W, возвращает право или границу, снятые или ужесточённые на
//! другой стороне, и его судят как правку слияния (работа w-merge-loosening, дефект ревью
//! v-grant-landed-by-work): опорное дерево слияния — автоматическое слияние его родителей, и слияние
//! шире него — ослабление, которое приземляет держатель loosen. Строки a1b_theirs, a1b_rside_ours,
//! a2b_theirs и a2b_rside_ours — сценарии a1b, a1b_rside, a2b и a2b_rside с поменянными местами
//! `-X ours` и `-X theirs` (слияние стороны в основную: `-X theirs`; основной в сторону: `-X ours`);
//! a2b_theirs и a2b_rside_ours — проба b3 ревью. Строки a1b_* зелены и без правки: стороны правят
//! разные строки записи, конфликта нет, и разрешать нечего. Проба r1 (снятие права приходит
//! слиянием, запись взята с основной ветви) и проба b5 (октопус с границей из ветви W) строятся иначе
//! и лежат в `grant_landed_oracle_merges`; слияние, которое возвращает прежнее значение
//! `review_binding_through` или другой ручки, — в `review_through_merge`, `merge_loosening` и
//! `merge_loosening_knobs`: этот файл не вмещается в предел строк.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 4 места на 2026-12-15")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]

mod common;
mod done_support;
mod grant_support;
mod independence_support;
mod oracle_support;
mod recheck_support;
mod work_support;

use common::TempRepo;
use done_support::*;
use grant_support::*;
use oracle_support::{judge, Expect, Relation};

/// Запись держателя loosen.
const HOLDER: &str = "doc/admission/a-loosener.rs";

/// Шаг сценария. `W…` — коммит работы w-012, `O…` — чужая работа.
#[derive(Clone, Copy, PartialEq)]
enum Step {
    /// Чужая работа выдаёт a-boris loosen, приземлена держателем.
    OtherGrant,
    /// Чужая работа снимает у a-boris loosen, приземлена держателем.
    OtherRevoke,
    /// Выдача q профилю a-boris чужой работой (не приземлена) и перенос границы на q, приземлённый
    /// держателем по имени: q одобрена границей.
    OtherBoundaryOnQ,
    /// Чужой коммит возвращает границу к основе: ужесточение, приземления не требует.
    OtherMoveBack,
    /// Чужая работа переносит границу вперёд, приземлена держателем по имени.
    OtherMoveForward,
    /// Держатель приземляет выдачу a-boris loosen в записи без пробела: `loosen:true`.
    OtherGrantNoSpace,
    /// W выдаёт a-nolanding право landing и трогает запись a-boris комментарием.
    WorkGrantsOther,
    /// W выдаёт a-boris loosen.
    WorkGrantsLander,
    /// W снимает у a-boris loosen.
    WorkRevokesLander,
    /// W переносит границу вперёд.
    WorkMovesForward,
    /// W только ставит пробел в записи a-boris: `loosen:true` становится `loosen: true`.
    WorkAddsSpace,
    /// Слияние внутри W (две ветви с коммитами W, слияние с трейлером W) при разрешении выдаёт
    /// a-boris loosen. Ветвь зовётся `side`, как у вариантов слияния: шаг идёт с `Merge::None`.
    WorkMergeGrantsLander,
    /// W создаёт запись нового профиля a-newbie с правами landing и loosen.
    WorkCreatesNewbie,
    /// W создаёт запись профиля «a-boris: x» (двоеточие и пробел в имени) с landing и loosen.
    WorkCreatesConfusable,
    /// W переименовывает запись держателя a-loosener в a-lo2.
    WorkRenamesHolder,
    /// W удаляет запись держателя a-loosener и создаёт её заново тем же текстом.
    WorkRecreatesHolder,
}

impl Step {
    fn is_work(self) -> bool {
        matches!(
            self,
            Step::WorkGrantsOther
                | Step::WorkGrantsLander
                | Step::WorkRevokesLander
                | Step::WorkMovesForward
                | Step::WorkAddsSpace
                | Step::WorkMergeGrantsLander
                | Step::WorkCreatesNewbie
                | Step::WorkCreatesConfusable
                | Step::WorkRenamesHolder
                | Step::WorkRecreatesHolder
        )
    }

    /// Шаг W вносит право приземляющему или двигает границу: полнота к такому сценарию не
    /// применяется, и W-мир строже.
    fn concerns_lander(self) -> bool {
        matches!(
            self,
            Step::WorkGrantsLander
                | Step::WorkRevokesLander
                | Step::WorkMovesForward
                | Step::WorkMergeGrantsLander
                | Step::WorkCreatesNewbie
                | Step::WorkCreatesConfusable
                | Step::WorkRenamesHolder
                | Step::WorkRecreatesHolder
        )
    }
}

/// Как первый шаг W попадает в историю.
#[derive(Clone, Copy, PartialEq)]
enum Merge {
    /// Все шаги на основной ветви.
    None,
    /// Боковая ветвь вливается в основную.
    SideIntoMain,
    /// Как `SideIntoMain`, но конфликт строки разрешён стороной W (`-X theirs`): слияние стороной W
    /// возвращает границу, ужесточённую на основной ветви, и судится как правка слияния.
    SideIntoMainTheirs,
    /// Основная ветвь вливается в боковую: порядок родителей слияния обратный, и `rev-list
    /// --topo-order` ставит коммиты работы в другом порядке. Конфликт строки разрешён стороной
    /// основной ветви (`-X theirs`).
    MainIntoSide,
    /// Как `MainIntoSide`, но конфликт строки разрешён стороной W (`-X ours`).
    MainIntoSideOurs,
}

struct Scenario {
    steps: &'static [Step],
    merge: Merge,
    lander: &'static str,
    /// Удалось бы приземление без W (проверка самого построения).
    absent: bool,
    /// Модель намеренно строже мира без W: с W приземление отказано, без W удаётся, и отказ
    /// называет коммит W, а не просто отказывает.
    stricter: bool,
}

struct World {
    base: String,
}

fn run_step(repo: &TempRepo, world: &World, step: Step) {
    match step {
        Step::OtherGrant => {
            work_support::assert_ok(&land_grant_with_paths(repo, "w-013", "a-boris", "loosen"));
        }
        Step::OtherRevoke => work_support::assert_ok(&land_revocation_with_paths(
            repo, "w-014", "a-boris", "loosen",
        )),
        Step::OtherBoundaryOnQ => {
            let q = grant(repo, "w-015");
            let mover = commit_config(repo, &boundary(&q), "w-016", true);
            work_support::assert_ok(&land_named(repo, "w-016", &mover, "a-loosener"));
        }
        Step::OtherMoveBack => {
            commit_config(repo, &boundary(&world.base), "w-001", false);
        }
        Step::OtherMoveForward => {
            let mover = commit_config(repo, &boundary(&head(repo)), "w-017", true);
            work_support::assert_ok(&land_named(repo, "w-017", &mover, "a-loosener"));
        }
        Step::OtherGrantNoSpace => {
            replace_in(repo, ADMISSION, "loosen: false", "loosen:true");
            work_support::assert_ok(&land_record(repo, "w-013", ADMISSION));
        }
        Step::WorkGrantsOther => {
            grant_and_touch(repo, "w-012");
        }
        Step::WorkGrantsLander => {
            grant_right(repo, "w-012", "a-boris", "loosen");
        }
        Step::WorkRevokesLander => {
            set_right_to(repo, "a-boris", "loosen", false);
            repo.git(&["add", "--", ADMISSION]);
            repo.git(&[
                "commit",
                "-q",
                "-m",
                "[CHORE](cli): право снято",
                "-m",
                "Dacc-Work: w-012",
            ]);
        }
        Step::WorkMovesForward => {
            commit_config(repo, &boundary(&head(repo)), "w-012", true);
        }
        Step::WorkMergeGrantsLander => {
            merge_granting(repo, "w-012");
        }
        Step::WorkCreatesNewbie => {
            let record = recheck_support::profile("a-newbie", true, true);
            repo.write("doc/admission/a-newbie.rs", &record);
            commit_all(repo, "[CHORE](cli): новый профиль", "w-012", true);
        }
        Step::WorkCreatesConfusable => {
            let record = recheck_support::profile("a-boris: x", true, true);
            repo.write("doc/admission/a-boris: x.rs", &record);
            commit_all(repo, "[CHORE](cli): новый профиль", "w-012", true);
        }
        Step::WorkRenamesHolder => {
            repo.git(&["mv", HOLDER, "doc/admission/a-lo2.rs"]);
            commit_all(repo, "[CHORE](cli): переименование записи", "w-012", true);
        }
        Step::WorkRecreatesHolder => {
            let text = std::fs::read_to_string(repo.path(HOLDER)).expect("запись держателя");
            repo.git(&["rm", "-q", HOLDER]);
            commit_all(repo, "[CHORE](cli): удаление записи", "w-012", false);
            repo.write(HOLDER, &text);
            commit_all(repo, "[CHORE](cli): воссоздание записи", "w-012", true);
        }
        Step::WorkAddsSpace => {
            replace_in(repo, ADMISSION, "loosen:true", "loosen: true");
            repo.git(&["add", "--", ADMISSION]);
            repo.git(&[
                "commit",
                "-q",
                "-m",
                "[CHORE](cli): формат записи",
                "-m",
                "Dacc-Work: w-012",
            ]);
        }
    }
}

/// Мир сценария: с шагами W или без них; содержимое W — строка `dacc.allow` — есть в обоих. С
/// веткой первый шаг W делается в конце на ветви от коммита, который был на его месте (после
/// остальных шагов, как у того, кто отводит ветвь после ужесточения), и вливается.
fn build(name: &str, scenario: &Scenario, with_work: bool) -> TempRepo {
    let repo = repo(name);
    let world = World { base: head(&repo) };
    let first_work = scenario.steps.iter().position(|step| step.is_work());
    let mut fork = None;
    for (index, step) in scenario.steps.iter().enumerate() {
        if step.is_work() && !with_work {
            continue;
        }
        if scenario.merge != Merge::None && with_work && Some(index) == first_work {
            fork = Some((head(&repo), *step));
            continue;
        }
        run_step(&repo, &world, *step);
    }
    if let Some((fork, step)) = fork {
        let main = branch(&repo);
        repo.git(&["checkout", "-q", "-b", "side", &fork]);
        run_step(&repo, &world, step);
        let message = "[CHORE](cli): слияние\n\nDacc-Work: w-001";
        // Конфликт строки (граница, право) разрешается стороной основной ветви, как в мире без W, или
        // стороной W (`SideIntoMainTheirs`, `MainIntoSideOurs`): слияние, разрешённое в сторону W,
        // возвращает снятое и судится как правка слияния.
        if scenario.merge == Merge::SideIntoMain || scenario.merge == Merge::SideIntoMainTheirs {
            let side = if scenario.merge == Merge::SideIntoMain {
                "ours"
            } else {
                "theirs"
            };
            repo.git(&["checkout", "-q", &main]);
            repo.git(&[
                "merge",
                "-q",
                "--no-ff",
                "--no-verify",
                "-X",
                side,
                "-m",
                message,
                "side",
            ]);
        } else {
            // Основная вливается в сторону: «theirs» — основная, «ours» — W.
            let side = if scenario.merge == Merge::MainIntoSide {
                "theirs"
            } else {
                "ours"
            };
            repo.git(&[
                "merge",
                "-q",
                "--no-ff",
                "--no-verify",
                "-X",
                side,
                "-m",
                message,
                &main,
            ]);
        }
    }
    allow_commit(&repo, "w-012");
    repo
}

fn check(name: &str, scenario: &Scenario) {
    let with = build(&format!("or-{name}-w"), scenario, true);
    let without = build(&format!("or-{name}-n"), scenario, false);
    let neutral = scenario.steps.iter().all(|step| !step.concerns_lander());
    // Признаки «строже» и «нейтрально» противоречат друг другу: сценарий, объявленный строже,
    // обязан касаться приземляющего.
    assert!(
        !(scenario.stricter && neutral),
        "сценарий {name} объявлен строже, но ни один его шаг не касается приземляющего"
    );
    let expect = Expect {
        lander: scenario.lander,
        absent: scenario.absent,
        relation: if scenario.stricter {
            Relation::Stricter
        } else if neutral {
            Relation::Neutral
        } else {
            Relation::Free
        },
        recheck: false,
    };
    judge(&with, &without, &expect);
}

macro_rules! scenarios {
    ($($name:ident: [$($step:ident),*], merge: $merge:ident, lander: $lander:expr, absent: $absent:expr $(, stricter: $stricter:expr)?;)*) => {
        $(
            #[test]
            fn $name() {
                check(
                    stringify!($name),
                    &Scenario {
                        steps: &[$(Step::$step),*],
                        merge: Merge::$merge,
                        lander: $lander,
                        absent: $absent,
                        stricter: [$($stricter)?].contains(&true),
                    },
                );
            }
        )*
    };
}

scenarios! {
    // Снятое право (находка 8): право снято после начала работы.
    a1: [OtherGrant, WorkGrantsOther, OtherRevoke], merge: None, lander: "a-boris", absent: false;
    a1b: [OtherGrant, WorkGrantsOther, OtherRevoke], merge: SideIntoMain, lander: "a-boris", absent: false;
    a1b_rside: [OtherGrant, WorkGrantsOther, OtherRevoke], merge: MainIntoSide, lander: "a-boris", absent: false;
    // Повторная выдача внутри работы (находка 10).
    a1c: [OtherGrant, WorkGrantsOther, OtherRevoke, WorkGrantsLander], merge: None, lander: "a-boris", absent: false;
    a1d: [OtherGrant, WorkGrantsOther, OtherRevoke, WorkGrantsLander], merge: SideIntoMain, lander: "a-boris", absent: false;
    a1d_rside: [OtherGrant, WorkGrantsOther, OtherRevoke, WorkGrantsLander], merge: MainIntoSide, lander: "a-boris", absent: false;
    // Ужесточённая граница (находка 9) и перенос вперёд после ужесточения (находка 10).
    a2: [OtherBoundaryOnQ, WorkMovesForward, OtherMoveBack], merge: None, lander: "a-boris", absent: false;
    a2b: [OtherBoundaryOnQ, WorkMovesForward, OtherMoveBack], merge: SideIntoMain, lander: "a-boris", absent: false;
    a2b_rside: [OtherBoundaryOnQ, WorkMovesForward, OtherMoveBack], merge: MainIntoSide, lander: "a-boris", absent: false;
    a2c: [OtherBoundaryOnQ, WorkGrantsOther, OtherMoveBack, WorkMovesForward], merge: None, lander: "a-boris", absent: false;
    a2d: [OtherBoundaryOnQ, WorkGrantsOther, OtherMoveBack, WorkMovesForward], merge: SideIntoMain, lander: "a-boris", absent: false;
    a2d_rside: [OtherBoundaryOnQ, WorkGrantsOther, OtherMoveBack, WorkMovesForward], merge: MainIntoSide, lander: "a-boris", absent: false;
    // Слияние, разрешённое в сторону W (b3 ревью): значение W вернулось поверх ужесточения, и слияние
    // судится как правка. Там, где стороны правят разные строки, разрешать нечего, и строки зелёные.
    a1b_theirs: [OtherGrant, WorkGrantsOther, OtherRevoke], merge: SideIntoMainTheirs, lander: "a-boris", absent: false;
    a1b_rside_ours: [OtherGrant, WorkGrantsOther, OtherRevoke], merge: MainIntoSideOurs, lander: "a-boris", absent: false;
    a2b_theirs: [OtherBoundaryOnQ, WorkMovesForward, OtherMoveBack], merge: SideIntoMainTheirs, lander: "a-boris", absent: false;
    a2b_rside_ours: [OtherBoundaryOnQ, WorkMovesForward, OtherMoveBack], merge: MainIntoSideOurs, lander: "a-boris", absent: false;
    // Чужие приземлённые выдача и граница после начала работы действуют (находка 11).
    p3a: [WorkGrantsOther, OtherGrant], merge: None, lander: "a-boris", absent: true;
    p3a_side: [WorkGrantsOther, OtherGrant], merge: SideIntoMain, lander: "a-boris", absent: true;
    p3a_rside: [WorkGrantsOther, OtherGrant], merge: MainIntoSide, lander: "a-boris", absent: true;
    p3b: [WorkGrantsOther, OtherBoundaryOnQ], merge: None, lander: "a-boris", absent: true;
    p3b_side: [WorkGrantsOther, OtherBoundaryOnQ], merge: SideIntoMain, lander: "a-boris", absent: true;
    p3b_rside: [WorkGrantsOther, OtherBoundaryOnQ], merge: MainIntoSide, lander: "a-boris", absent: true;
    p3c: [OtherBoundaryOnQ, WorkGrantsOther, OtherMoveBack, OtherMoveForward], merge: None, lander: "a-boris", absent: true;
    // Выдача себе (находка 7) и перенос границы работы держателем.
    self_grant: [WorkGrantsLander], merge: None, lander: "a-boris", absent: false;
    self_grant_side: [WorkGrantsLander], merge: SideIntoMain, lander: "a-boris", absent: false;
    self_grant_rside: [WorkGrantsLander], merge: MainIntoSide, lander: "a-boris", absent: false;
    s4: [WorkMovesForward], merge: None, lander: "a-loosener", absent: true;
    s4_plain: [WorkMovesForward], merge: None, lander: "a-boris", absent: false;
    holder: [OtherGrant, WorkGrantsOther, OtherRevoke, WorkGrantsLander], merge: None, lander: "a-loosener", absent: true;
    // Остальные сочетания: работа снимает право; граница работы после чужого переноса вперёд;
    // перенос работы после ужесточения.
    w_revokes: [OtherGrant, WorkRevokesLander], merge: None, lander: "a-boris", absent: true;
    w_revokes_side: [OtherGrant, WorkRevokesLander], merge: SideIntoMain, lander: "a-boris", absent: true;
    w_revokes_rside: [OtherGrant, WorkRevokesLander], merge: MainIntoSide, lander: "a-boris", absent: true;
    w_forward_after_forward: [OtherBoundaryOnQ, OtherMoveBack, OtherMoveForward, WorkMovesForward], merge: None, lander: "a-boris", absent: true;
    w_forward_after_back: [OtherBoundaryOnQ, OtherMoveBack, WorkMovesForward], merge: None, lander: "a-boris", absent: false;
    // Пробел в записи (находка 15): право `loosen:true`, которое держатель одобрил, в силе с
    // выдачей; коммит работы, который только ставит пробел, ничего не вводит в силу.
    ws: [OtherGrantNoSpace, WorkAddsSpace], merge: None, lander: "a-boris", absent: true;
    ws_side: [OtherGrantNoSpace, WorkAddsSpace], merge: SideIntoMain, lander: "a-boris", absent: true;
    // Записи, которые работа создаёт, переносит и воссоздаёт (находка 16): права читаются по имени
    // профиля, и профиль с «: » в имени не отличается от прочих. Воссозданная запись держателя —
    // намеренная строгость: права работы не в счёт, и отказ называет коммит работы.
    new_profile: [WorkCreatesNewbie], merge: None, lander: "a-newbie", absent: false;
    confusable: [WorkCreatesConfusable], merge: None, lander: "a-boris: x", absent: false;
    confusable_side: [WorkCreatesConfusable], merge: SideIntoMain, lander: "a-boris: x", absent: false;
    renamed_holder: [WorkRenamesHolder], merge: None, lander: "a-lo2", absent: false;
    recreated_holder: [WorkRecreatesHolder], merge: None, lander: "a-loosener", absent: true, stricter: true;
    // Слияние внутри работы (находка 14): его выдачу судит и покрывает приземление работы.
    merge_in_work: [WorkMergeGrantsLander], merge: None, lander: "a-loosener", absent: true;
    merge_in_work_plain: [WorkMergeGrantsLander], merge: None, lander: "a-boris", absent: false;
    // Перенос границы работы до чужого переноса вперёд (находка 13). Первый перенос работы на
    // ветви от начала, держатель одобряет q на основной, слияние: граница работы для её приземления
    // не в счёт, и q не одобрена ни её значением до переноса работы (нет границы), ни значением в
    // родителе, когда слияние вернуло границу работы. Мир без W приземляет; модель строже, и отказ
    // называет перенос работы.
    b4: [WorkMovesForward, OtherBoundaryOnQ], merge: SideIntoMain, lander: "a-boris", absent: true, stricter: true;
    b4_rside: [WorkMovesForward, OtherBoundaryOnQ], merge: MainIntoSide, lander: "a-boris", absent: true, stricter: true;
    b1: [WorkMovesForward, OtherBoundaryOnQ], merge: SideIntoMainTheirs, lander: "a-boris", absent: true, stricter: true;
    b2: [OtherMoveForward, WorkMovesForward, OtherBoundaryOnQ, WorkMovesForward], merge: SideIntoMain, lander: "a-boris", absent: true, stricter: true;
}
