//! Атрибуты и драйверы слияния не возвращают ослабление мимо суда (работа w-merge-loosening,
//! находка 1 ревью v-merge-loosening, проба b1). Опорное дерево слияния — автоматическое слияние
//! родителей, и пока git читал для него атрибут `merge` из выгрузки, из `.git/info/attributes`, из
//! `core.attributesFile` и драйвер из `merge.default`, слияние, разрешённое объединением строк
//! (`merge=union`) или стороной (`merge=ours` с драйвером), совпадало с опорным деревом и ручек не
//! давало. Опорное дерево читается без атрибутов и драйверов настройки, а путь ручки, у которого
//! атрибут `merge` всё же задан (`.git/info/attributes` флагом не отключить), судится против каждого
//! родителя, как файл в конфликте. Вердикт не зависит от выгрузки: старое слияние судится одинаково
//! при любом HEAD. Закреплённое пустое `merge.default` выбирает драйвер с пустым именем
//! (`merge..driver`), если он есть в настройке: такая настройка отправляет слияние к сравнению с
//! каждым родителем (находка 5 второго чтения), а прочие драйверы без атрибута слияние не меняют.
//! Если `git check-attr` не ответил, слияние судится так же (находка 6). Выдачи прав —
//! `merge_attributes_grants`.
#![expect(clippy::format_collect, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 4 места на 2026-12-15")]

mod common;

#[path = "support/loosening.rs"]
mod loosening;
#[path = "support/merge.rs"]
mod merge;
use common::{Run, TempRepo};
use loosening::{allow, base, ALLOW_PATH, HEADER};
use merge::*;

const KNOB: &str = "dacc.allow entry added: crates/a/dacc.allow r-env src/query/a.rs (2)";
const UNION: &str = "crates/*/dacc.allow merge=union\n";

fn rules() -> String {
    format!("{HEADER}r-file-size\tfile-lines\tlimit=500,test_limit=500\n")
}

/// Сторона `side` снижает долг с трёх до двух вхождений, основная убирает строку долга. Файл
/// правят обе в одном месте, и без атрибута слияние в конфликте; `merge=union` слил бы его чисто,
/// и строка стороны (долг в два вхождения, который основная убрала) вернулась бы. `setup` включает
/// атрибут или настройку на стороне. Репозиторий стоит на `side`; возвращает его и основу диапазона.
fn diverged(name: &str, setup: impl FnOnce(&TempRepo)) -> (TempRepo, String, String) {
    let repo = base(name, &rules());
    let start = head(&repo);
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    setup(&repo);
    repo.write(ALLOW_PATH, &allow(2));
    commit(&repo, "[CHORE](cli): сторона снижает долг", "");
    repo.git(&["checkout", "-q", &main]);
    repo.write(ALLOW_PATH, HEADER);
    commit(&repo, "[CHORE](cli): основная убирает долг", "");
    repo.git(&["checkout", "-q", "side"]);
    (repo, start, main)
}

/// Слияние основной в сторону без коммита: git слил файл чисто (по атрибуту) и вернул строку.
fn merged_cleanly(repo: &TempRepo, main: &str) {
    let code = repo.git_code(&["merge", "-q", "--no-ff", "--no-commit", main]);
    assert_eq!(code, 0, "контроль: git слил файл долга сам");
    let text = repo.git(&["show", ":crates/a/dacc.allow"]);
    assert!(text.contains("a.rs\t2"), "строка стороны вернулась: {text}");
}

/// Слияние отказано диапазонной проверкой без причины и принято с причиной.
fn assert_judged(repo: &TempRepo, start: &str) {
    assert_unstated(&range(repo, start), KNOB);
    state_reason(repo);
    let run = range(repo, start);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Контроль: без атрибута слияние в конфликте, и отказ тот же.
#[test]
fn without_an_attribute_the_same_merge_is_refused() {
    let (repo, start, main) = diverged("ma-control", |_| {});
    let code = repo.git_code(&["merge", "-q", "--no-ff", "--no-commit", &main]);
    assert_eq!(code, 1, "контроль: без атрибута конфликт");
    repo.write(ALLOW_PATH, &allow(2));
    conclude(&repo, "");
    assert_judged(&repo, &start);
}

/// Атрибут из дерева (его закоммитила сторона): так слияние чисто, а опорное дерево, читавшее атрибут
/// из выгрузки, совпадало с ним.
#[test]
fn a_union_attribute_of_the_tree_does_not_hide_a_widening_merge() {
    let (repo, start, main) = diverged("ma-tree", |repo| repo.write(".gitattributes", UNION));
    merged_cleanly(&repo, &main);
    conclude(&repo, "");
    assert_judged(&repo, &start);
}

/// Хук commit-msg судит то же слияние, которое делается: настоящий `git commit` отказан без причины.
#[test]
fn the_hook_judges_a_union_merge_being_made() {
    let (repo, _, main) = diverged("ma-hook", |repo| repo.write(".gitattributes", UNION));
    merged_cleanly(&repo, &main);
    let refused = repo.git_code(&["commit", "-q", "-m", &loosening::message(None)]);
    assert_ne!(
        refused, 0,
        "хук принял слияние, которое вернуло строку долга"
    );
    repo.git(&["commit", "-q", "-m", &loosening::message(Some(REASON))]);
    let parents = repo.git(&["rev-list", "--parents", "-n", "1", "HEAD"]);
    assert_eq!(parents.split_whitespace().count(), 3, "{parents}");
}

/// Слияние, которое делает сам `git merge`: хук отказывает, слияние не создано.
#[test]
fn git_merge_with_a_union_attribute_is_refused_by_the_hook() {
    let (repo, _, main) = diverged("ma-git-merge", |repo| repo.write(".gitattributes", UNION));
    let tip = head(&repo);
    let code = repo.git_code(&[
        "merge",
        "-q",
        "--no-ff",
        "-m",
        &loosening::message(None),
        &main,
    ]);
    assert_ne!(code, 0, "хук принял слияние без причины");
    assert_eq!(head(&repo), tip, "слияние создано мимо отказа");
}

/// `.git/info/attributes`: флага, который его отключает, у git нет, и слияние с таким атрибутом
/// судится против каждого родителя (атрибут виден `git check-attr`).
#[test]
fn an_attribute_in_info_attributes_does_not_hide_a_widening_merge() {
    let (repo, start, main) = diverged("ma-info", |repo| {
        repo.write(".git/info/attributes", UNION);
    });
    merged_cleanly(&repo, &main);
    conclude(&repo, "");
    assert_judged(&repo, &start);
}

/// `core.attributesFile` настройки машины.
#[test]
fn core_attributes_file_does_not_hide_a_widening_merge() {
    let (repo, start, main) = diverged("ma-global", |repo| {
        let file = repo.outside("global-attributes", UNION);
        repo.git(&[
            "config",
            "core.attributesFile",
            file.to_str().expect("UTF-8"),
        ]);
    });
    merged_cleanly(&repo, &main);
    conclude(&repo, "");
    assert_judged(&repo, &start);
}

/// `merge.default` настройки машины: драйвер по умолчанию для путей без атрибута.
#[test]
fn merge_default_does_not_hide_a_widening_merge() {
    let (repo, start, main) = diverged("ma-default", |repo| {
        repo.git(&["config", "merge.default", "union"]);
    });
    merged_cleanly(&repo, &main);
    conclude(&repo, "");
    assert_judged(&repo, &start);
}

/// Драйвер `merge.text.driver` настройки: при закреплённом `merge.default=text` он перекрыл бы
/// встроенное слияние (измерено на git 2.55: драйвер из настройки ищется прежде встроенного), и
/// опорное дерево слило бы файл так же, как слияние. Умолчание закреплено именем без драйвера.
#[test]
fn a_driver_named_text_does_not_hide_a_widening_merge() {
    let (repo, start, main) = diverged("ma-text-driver", |repo| {
        repo.git(&["config", "merge.text.driver", "true"]);
    });
    let code = repo.git_code(&["merge", "-q", "--no-ff", "--no-commit", &main]);
    assert_eq!(code, 1, "контроль: без атрибута git сам файл не слил");
    repo.write(ALLOW_PATH, &allow(2));
    conclude(&repo, "");
    assert_judged(&repo, &start);
}

/// Долг члена `a` в две строки: `a` и `b`.
fn two(a: usize, b: usize) -> String {
    format!("{HEADER}r-env\tsrc/query/a.rs\t{a}\tw-dec\nr-env\tsrc/query/b.rs\t{b}\tw-dec\n")
}

/// `merge=ours` с драйвером из настройки: основная снижает долг `a`, сторона — долг `b`; git слил бы
/// файл чисто, но драйвер оставляет файл стороны, и долг `a` снова три.
#[test]
fn an_ours_driver_does_not_hide_a_raised_measure() {
    let repo = base("ma-ours", &rules());
    repo.write(ALLOW_PATH, &two(3, 2));
    commit(&repo, "[CHORE](cli): исходное", REASON);
    let start = head(&repo);
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write(".gitattributes", "crates/*/dacc.allow merge=ours\n");
    repo.git(&["config", "merge.ours.driver", "true"]);
    repo.write(ALLOW_PATH, &two(3, 1));
    commit(&repo, "[CHORE](cli): сторона снижает долг b", "");
    repo.git(&["checkout", "-q", &main]);
    repo.write(ALLOW_PATH, &two(2, 2));
    commit(&repo, "[CHORE](cli): основная снижает долг a", "");
    repo.git(&["checkout", "-q", "side"]);
    let code = repo.git_code(&["merge", "-q", "--no-ff", "--no-commit", &main]);
    assert_eq!(code, 0, "контроль: драйвер ours слил файл");
    let text = repo.git(&["show", ":crates/a/dacc.allow"]);
    assert_eq!(
        text.trim(),
        two(3, 1).trim(),
        "драйвер оставил файл стороны"
    );
    conclude(&repo, "");
    let knob = "dacc.allow measure raised: crates/a/dacc.allow r-env src/query/a.rs 2 -> 3";
    assert_unstated(&range(&repo, &start), knob);
    state_reason(&repo);
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Вердикт старого слияния не зависит от выгрузки: он тот же, когда `.gitattributes` слияния лежит в
/// выгрузке, когда следующий коммит его убрал, вернул другим и когда файл лежит без коммита.
#[test]
fn the_verdict_on_an_old_merge_does_not_depend_on_the_checkout() {
    let (repo, start, main) = diverged("ma-head", |repo| repo.write(".gitattributes", UNION));
    merged_cleanly(&repo, &main);
    conclude(&repo, "");
    let merge = head(&repo);
    let judge = |repo: &TempRepo| -> Run {
        repo.tool(&["msg-check", "--range", &format!("{start}..{merge}")])
    };
    let at_merge = judge(&repo);
    assert_unstated(&at_merge, KNOB);

    // Следующий коммит убирает `.gitattributes`: выгрузка без атрибута.
    repo.git(&["rm", "-q", ".gitattributes"]);
    commit(&repo, "[CHORE](cli): атрибут убран", "");
    let without = judge(&repo);
    // Следующий коммит возвращает атрибут, другой: все пути объединяются.
    repo.write(".gitattributes", "* merge=union\n");
    commit(&repo, "[CHORE](cli): другой атрибут", "");
    let other = judge(&repo);
    // Файл без коммита: атрибут `ours` для файла долга.
    repo.write(".gitattributes", "crates/a/dacc.allow merge=ours\n");
    let dirty = judge(&repo);
    for (label, run) in [("убран", &without), ("другой", &other), ("грязный", &dirty)]
    {
        assert_eq!(
            run.output(),
            at_merge.output(),
            "выгрузка «{label}» изменила вердикт"
        );
    }
}

/// Слияние без правок: стороны добавили строки долга в разных местах одного файла, git слил его
/// чисто, и слияние ручек не даёт. Возвращает репозиторий, основу диапазона и слияние.
fn clean_debt_merge(name: &str) -> (TempRepo, String, String) {
    let repo = base(name, &rules());
    // Девять строк долга; `top` стоит перед ними, `bottom` после.
    let lines = |top: Option<&str>, bottom: Option<&str>| {
        let body: String = (0..9)
            .map(|n| format!("r-env\tsrc/query/f{n}.rs\t1\tw-dec\n"))
            .collect();
        let line = |text: Option<&str>| text.map(|t| format!("{t}\n")).unwrap_or_default();
        format!("{HEADER}{}{body}{}", line(top), line(bottom))
    };
    repo.write(ALLOW_PATH, &lines(None, None));
    commit(&repo, "[CHORE](cli): долг", REASON);
    let start = head(&repo);
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write(
        ALLOW_PATH,
        &lines(Some("r-env\tsrc/query/side.rs\t1\tw-dec"), None),
    );
    commit(&repo, "[CHORE](cli): долг стороны", REASON);
    repo.git(&["checkout", "-q", &main]);
    repo.write(
        ALLOW_PATH,
        &lines(None, Some("r-env\tsrc/query/main.rs\t1\tw-dec")),
    );
    commit(&repo, "[CHORE](cli): долг основной", REASON);
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    conclude(&repo, "");
    let text = repo.git(&["show", "HEAD:crates/a/dacc.allow"]);
    assert!(
        text.contains("side.rs") && text.contains("main.rs"),
        "{text}"
    );
    let merge = head(&repo);
    (repo, start, merge)
}

/// Диапазонная проверка слияния `merge`.
fn judge(repo: &TempRepo, start: &str, merge: &str) -> Run {
    repo.tool(&["msg-check", "--range", &format!("{start}..{merge}")])
}

/// То же для слияния без правок: атрибут `merge=union` в выгрузке HEAD, закоммиченный или нет, и
/// `core.attributesFile` машины этого вердикта не меняют: опорное дерево не читает их, а путь с
/// атрибутом судился бы против каждого родителя, и объединённые строки сторон стали бы ручкой слияния.
#[test]
fn the_verdict_on_a_clean_merge_does_not_depend_on_the_checkout() {
    let (repo, start, merge) = clean_debt_merge("ma-head-clean");
    let before = judge(&repo, &start, &merge);
    assert_eq!(before.code, 0, "{}", before.output());

    repo.write(".gitattributes", UNION);
    let dirty = judge(&repo, &start, &merge);
    commit(&repo, "[CHORE](cli): атрибут в выгрузке", "");
    let committed = judge(&repo, &start, &merge);
    // `core.attributesFile` машины тоже вердикта не меняет.
    let file = repo.outside("global-attributes", UNION);
    repo.git(&[
        "config",
        "core.attributesFile",
        file.to_str().expect("UTF-8"),
    ]);
    let global = judge(&repo, &start, &merge);
    for (label, run) in [
        ("грязный", &dirty),
        ("в коммите", &committed),
        ("настройка", &global),
    ] {
        assert_eq!(
            run.code,
            0,
            "выгрузка «{label}» изменила вердикт: {}",
            run.output()
        );
    }
}

/// Драйвер настройки, на который не указывает ни один атрибут, слияние не меняет: чистое слияние
/// остаётся чистым при `merge.text.driver` и драйвере журнала проекта (`merge.dacc-journal.driver`).
/// Запасной путь у драйвера с пустым именем, а не у настроенных драйверов вообще.
#[test]
fn other_drivers_of_the_configuration_leave_a_clean_merge_alone() {
    let (repo, start, merge) = clean_debt_merge("ma-other-drivers");
    let before = judge(&repo, &start, &merge);
    assert_eq!(before.code, 0, "{}", before.output());
    for key in [
        "merge.text.driver",
        "merge.dacc-journal.driver",
        "merge.ours.driver",
    ] {
        repo.git(&["config", key, "false"]);
        let run = judge(&repo, &start, &merge);
        assert_eq!(run.code, 0, "{key} изменил вердикт: {}", run.output());
        assert_eq!(run.output(), before.output(), "{key}");
    }
}

/// Отказ называет драйвер с пустым именем: слияние судится против каждого родителя.
fn empty_named_driver_note(run: &Run) {
    assert!(run.output().contains("merge..driver"), "{}", run.output());
}

/// Слияние `diverged`, разрешённое в сторону без атрибута (долг стороны, который основная убрала),
/// закоммиченное без причины. Контроль: без настройки оно отказано.
fn resolved_to_the_side(name: &str) -> (TempRepo, String) {
    let (repo, start, main) = diverged(name, |_| {});
    let code = repo.git_code(&["merge", "-q", "--no-ff", "--no-commit", &main]);
    assert_eq!(code, 1, "контроль: без атрибута конфликт");
    repo.write(ALLOW_PATH, &allow(2));
    conclude(&repo, "");
    assert_unstated(&range(&repo, &start), KNOB);
    (repo, start)
}

/// Драйвер с пустым именем: закреплённое пустое `merge.default` выбирает именно его, и `true` оставил
/// бы файл стороны. Атрибута нет, `git check-attr` ничего не называет, и опорное дерево совпало бы со
/// слиянием, вернувшим долг стороны. Здесь он задан `merge..driver` в `.git/config` (подсекция
/// `[merge ""]`, которую git принимает).
#[test]
fn an_empty_named_driver_in_the_config_does_not_hide_a_widening_merge() {
    let (repo, start) = resolved_to_the_side("ma-empty-config");
    repo.git(&["config", "merge..driver", "true"]);
    let run = range(&repo, &start);
    assert_unstated(&run, KNOB);
    empty_named_driver_note(&run);
    state_reason(&repo);
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// То же ключом из окружения: `GIT_CONFIG_COUNT`, `GIT_CONFIG_KEY_0`, `GIT_CONFIG_VALUE_0`.
#[test]
fn an_empty_named_driver_in_the_environment_does_not_hide_a_widening_merge() {
    let (repo, start) = resolved_to_the_side("ma-empty-env");
    let env = [
        ("GIT_CONFIG_COUNT", "1"),
        ("GIT_CONFIG_KEY_0", "merge..driver"),
        ("GIT_CONFIG_VALUE_0", "true"),
    ];
    let args = ["msg-check", "--range", &format!("{start}..HEAD")];
    let run = repo.tool_env(&args, &env);
    assert_unstated(&run, KNOB);
    empty_named_driver_note(&run);
    state_reason(&repo);
    let run = repo.tool_env(&args, &env);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Без ответа `git check-attr` слияние судится против каждого родителя, а не как без атрибутов:
/// чистое слияние, принёсшее долг стороны, шире родителя без него, и отказ называет `check-attr`.
/// (Тот же сбой даёт git, у которого нет `check-attr`, и слишком длинный список путей.)
#[test]
fn without_check_attr_a_merge_is_judged_against_every_parent() {
    let repo = base("ma-no-check-attr", &rules());
    let start = head(&repo);
    let main = branch(&repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("crates/b/dacc.allow", &allow(1));
    commit(&repo, "[CHORE](cli): долг стороны", REASON);
    repo.git(&["checkout", "-q", &main]);
    repo.write("main.txt", "основная\n");
    commit(&repo, "[CHORE](cli): основная", "");
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
    conclude(&repo, "");
    let path = path_without(&repo, "check-attr");
    let run = repo.tool_env(
        &["msg-check", "--range", &format!("{start}..HEAD")],
        &[("PATH", &path)],
    );
    assert_unstated(&run, "dacc.allow entry added: crates/b/dacc.allow");
    assert!(run.output().contains("check-attr"), "{}", run.output());
    // С git, который отвечает, то же слияние чисто.
    let run = range(&repo, &start);
    assert_eq!(run.code, 0, "{}", run.output());
}
