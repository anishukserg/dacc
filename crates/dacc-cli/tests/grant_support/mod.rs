//! Общие помощники сценариев выдачи прав и её приземления (работа
//! w-grant-landed-by-work): репозиторий с начатым журналом, выдача права профилю,
//! приземление работы ритуалом решения 79 и приземление следующей работы профилем,
//! получившим право, расхождение веток, дописанные руками события `self`.

#![allow(dead_code, reason = "общий модуль: часть бинарей использует не всё")]
#![expect(clippy::expect_used, reason = "LINT-DEBT: 3 места на 2026-12-15")]
#![expect(
    clippy::let_underscore_must_use,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(clippy::string_slice, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(unreachable_pub, reason = "LINT-DEBT: 36 мест на 2026-12-15")]
#![expect(unused_qualifications, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common::{Run, TempRepo};
use crate::done_support::*;
use crate::independence_support::*;
use crate::recheck_support::*;

pub const ADMISSION: &str = "doc/admission/a-boris.rs";
pub const LOOSEN: &str = "Dacc-Loosen: осознанное решение";

/// Работы: w-010 радиуса Crate приземляется ритуалом решения 79, w-011 — следующая
/// работа, которую приземляет профиль a-boris, получивший право, w-012 и w-013 —
/// чужие работы и работы, приземляемые с путями или от других профилей, w-014
/// начинает журнал. Выдача до первого события журнала — начало истории и одобрена
/// без приземления, поэтому журнал начат захватом w-014 раньше всех выдач.
pub fn repo(name: &str) -> TempRepo {
    let works = [
        ("w-010", Some("Crate")),
        ("w-011", None),
        ("w-012", None),
        ("w-013", None),
        ("w-014", None),
        ("w-015", None),
        ("w-016", None),
        ("w-017", None),
    ];
    let repo = recheck_repo(name, &works);
    crate::work_support::ignore_probe_build(&repo);
    // a-holder держит loosen и не держит irreversible: ему есть что выдать себе.
    repo.write(
        "doc/admission/a-holder.rs",
        &crate::recheck_support::profile("a-holder", true, true)
            .replace("irreversible: true", "irreversible: false"),
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): профиль держателя",
        "-m",
        &format!("Dacc-Work: w-001\n{LOOSEN}"),
    ]);
    start(&repo, "w-014", "a-anna");
    repo
}

/// Право `right` профиля `profile` в записи допуска, записано в рабочее дерево.
pub fn set_right(repo: &TempRepo, profile: &str, right: &str) {
    set_right_to(repo, profile, right, true);
}

/// Право `right` профиля `profile` в записи допуска принимает значение `value`.
pub fn set_right_to(repo: &TempRepo, profile: &str, right: &str, value: bool) {
    let path = format!("doc/admission/{profile}.rs");
    let record = std::fs::read_to_string(repo.path(&path)).expect("запись профиля");
    let (was, now) = (format!("{right}: {}", !value), format!("{right}: {value}"));
    assert!(record.contains(&was), "{record}");
    repo.write(&path, &record.replace(&was, &now));
}

/// Профиль a-boris с правом loosen, записан в рабочее дерево.
pub fn widen(repo: &TempRepo) {
    set_right(repo, "a-boris", "loosen");
}

/// Коммит работы `work`: профиль `profile` получает право `right`.
pub fn grant_right(repo: &TempRepo, work: &str, profile: &str, right: &str) -> String {
    set_right(repo, profile, right);
    let path = format!("doc/admission/{profile}.rs");
    repo.git(&["add", "--", &path]);
    let trailers = format!("Dacc-Work: {work}\n{LOOSEN}");
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): право профилю",
        "-m",
        &trailers,
    ]);
    head(repo)
}

/// Коммит работы `work`: профиль a-boris получает право loosen.
pub fn grant(repo: &TempRepo, work: &str) -> String {
    grant_right(repo, work, "a-boris", "loosen")
}

/// Коммит содержимого работы `work`: функция и тест на неё.
pub fn content(repo: &TempRepo, work: &str) -> String {
    feature(repo);
    repo.commit_work("[FEAT](cli): значение", work);
    head(repo)
}

/// Приземление работы `work` ритуалом решения 79: ревью называет коммит содержимого
/// `content`, `work done` без путей приземляет коммит одного журнала. Выдачу
/// приземляет a-loosener: у него есть право loosen.
pub fn land(repo: &TempRepo, work: &str, content: &str) -> Run {
    land_by(repo, work, content, "a-loosener")
}

/// То же под профилем `executor`.
pub fn land_by(repo: &TempRepo, work: &str, content: &str, executor: &str) -> Run {
    review_of(repo, work, content);
    done_by(repo, work, executor)
}

/// Ревью работы `work`, прочитавшее коммит содержимого `content`, отдельным коммитом.
pub fn review_of(repo: &TempRepo, work: &str, content: &str) {
    let slug = format!("v-{}", &work[2..]);
    add_review_naming(repo, &slug, work, "a-sonnet", &[RESOLVED], content);
}

/// `work done <work>` без путей под профилем `executor`.
pub fn done_by(repo: &TempRepo, work: &str, executor: &str) -> Run {
    repo.tool_env(
        &["work", "done", work, "-m", "[FEAT](cli): приземление"],
        &[("DACC_EXECUTOR", executor)],
    )
}

/// `work land <work> --commit <commit>` под профилем `executor`: приземление по имени коммита.
pub fn land_named(repo: &TempRepo, work: &str, commit: &str, executor: &str) -> Run {
    repo.tool_env(
        &["work", "land", work, "--commit", commit],
        &[("DACC_EXECUTOR", executor)],
    )
}

/// Приземление работы `work`, выдающей право `right` профилю `profile`, вместе с
/// содержанием: `work done` с путём записи профиля, коммит приземления несёт и
/// выдачу, и `commit = "self"`.
pub fn land_grant_with_paths(repo: &TempRepo, work: &str, profile: &str, right: &str) -> Run {
    set_right(repo, profile, right);
    repo.tool_env(
        &[
            "work",
            "done",
            work,
            "-m",
            "[CHORE](cli): право профилю",
            "--trailer",
            LOOSEN,
            "--",
            &format!("doc/admission/{profile}.rs"),
        ],
        &[("DACC_EXECUTOR", "a-loosener")],
    )
}

/// Следующая работа `work`: ослабление, которое приземляет `executor`.
pub fn loosen_done(repo: &TempRepo, work: &str, executor: &str) -> Run {
    repo.write("dacc.allow", "r-file-size\tsrc/big.rs\t600\tw-001\n");
    repo.tool_env(
        &[
            "work",
            "done",
            work,
            "-m",
            "[CHORE](cli): долг",
            "--trailer",
            LOOSEN,
            "--",
            "dacc.allow",
        ],
        &[("DACC_EXECUTOR", executor)],
    )
}

/// Следующее ослабление работы `work` профилем `executor`, когда строка `allow_commit` уже в
/// дереве: добавляется вторая строка `dacc.allow`.
pub fn loosen_more(repo: &TempRepo, work: &str, executor: &str) -> Run {
    repo.write(
        "dacc.allow",
        "r-file-size\tsrc/big.rs\t600\tw-001\nr-file-size\tsrc/other.rs\t700\tw-001\n",
    );
    repo.tool_env(
        &[
            "work",
            "done",
            work,
            "-m",
            "[CHORE](cli): долг",
            "--trailer",
            LOOSEN,
            "--",
            "dacc.allow",
        ],
        &[("DACC_EXECUTOR", executor)],
    )
}

/// Слияние внутри работы `work`: ветвь `side` и основная получают по коммиту работы, слияние
/// несёт её трейлер и при разрешении выдаёт a-boris право loosen. Возвращает коммит слияния.
pub fn merge_granting(repo: &TempRepo, work: &str) -> String {
    let main = branch(repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    repo.write("side.txt", "сторона\n");
    commit_all(repo, "[CHORE](cli): сторона", work, false);
    repo.git(&["checkout", "-q", &main]);
    repo.write("main.txt", "основная\n");
    commit_all(repo, "[CHORE](cli): основная", work, false);
    merge_unfinished(repo);
    widen(repo);
    conclude_merge(repo, work)
}

/// Отказ `unlanded-grant`, который называет коммит выдачи и его работу; коммита
/// нет, журнал нетронут.
pub fn assert_unlanded(
    repo: &TempRepo,
    run: &Run,
    grant: &str,
    work: &str,
    before: &str,
    journal: &str,
) {
    assert_refused_untouched(repo, run, before, journal);
    assert!(run.stdout.contains("unlanded-grant"), "{}", run.output());
    assert!(run.stdout.contains(&grant[..12]), "{}", run.output());
    assert!(run.stdout.contains(work), "{}", run.output());
}

/// Приземление следующей работы принято: нет `unlanded-grant`, коммит создан.
pub fn assert_lands(run: &Run) {
    assert!(!run.stdout.contains("unlanded-grant"), "{}", run.output());
    crate::work_support::assert_ok(run);
}

pub fn branch(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "--abbrev-ref", "HEAD"])
        .trim()
        .to_owned()
}

/// Ветка `side` и основная ветка расходятся: сторона получает коммиты `on_side`,
/// основная — коммит `main.txt`. Возвращает имя основной ветки, репозиторий стоит
/// на ней.
pub fn diverge(repo: &TempRepo, on_side: impl FnOnce(&TempRepo)) -> String {
    let main = branch(repo);
    repo.git(&["checkout", "-q", "-b", "side"]);
    on_side(repo);
    repo.git(&["checkout", "-q", &main]);
    repo.write("main.txt", "основная\n");
    repo.commit_work("[CHORE](cli): основная ветка", "w-001");
    main
}

/// Слияние стороны без коммита: правки разрешения слияния пишутся поверх.
pub fn merge_unfinished(repo: &TempRepo) {
    repo.git(&["merge", "-q", "--no-ff", "--no-commit", "side"]);
}

/// Коммит слияния с трейлером работы `work`, мимо хука.
pub fn conclude_merge(repo: &TempRepo, work: &str) -> String {
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): слияние стороны",
        "-m",
        &format!("Dacc-Work: {work}"),
    ]);
    head(repo)
}

/// Журнал-только коммит с приземлением `self` работы `work` на дерево HEAD,
/// написанным руками: `executor` — исполнитель событий (`None` — события прежней
/// формы без исполнителя), `bootstrap` — пометка начального приземления.
pub fn forge_self_landing(repo: &TempRepo, work: &str, executor: Option<&str>, bootstrap: bool) {
    let tree = tree_of(repo, "HEAD");
    let by = executor.map_or(String::new(), |profile| {
        format!("executor = \"{profile}\"\n")
    });
    let mark = if bootstrap {
        "bootstrap = \"true\"\n"
    } else {
        ""
    };
    forge(
        repo,
        &format!(
            "[[events]]\nevent = \"started\"\nwork = \"{work}\"\n{AT}\n{by}[[events]]\nevent = \"gate\"\nwork = \"{work}\"\n{AT}\ngate = \"commit\"\ntree = \"{tree}\"\npassed = \"1\"\ntotal = \"1\"\nattacks = \"0\"\n{by}{mark}[[events]]\nevent = \"landed\"\nwork = \"{work}\"\n{AT}\ncommit = \"self\"\ntree = \"{tree}\"\n{by}{mark}"
        ),
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[PLAN](cli): журнал",
        "-m",
        "Dacc-Work: w-001",
    ]);
}

/// Настройка, которую нынешний разбор не принимает: ключ переименован.
pub const BROKEN: &str = "doctest_floor = \"0\"\nwip_limit = \"1\"\n";

/// Коммит `dacc.toml` с текстом `text` мимо хука (хук отказал бы нечитаемой настройке);
/// `loosen` добавляет трейлер `Dacc-Loosen`.
pub fn commit_config(repo: &TempRepo, text: &str, work: &str, loosen: bool) -> String {
    repo.write("dacc.toml", text);
    repo.git(&["add", "--", "dacc.toml"]);
    let trailers = if loosen {
        format!("Dacc-Work: {work}\n{LOOSEN}")
    } else {
        format!("Dacc-Work: {work}")
    };
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        "[CHORE](cli): настройка",
        "-m",
        &trailers,
    ]);
    head(repo)
}

/// Настройка, которая вводит границу на коммит `grant`.
pub fn boundary(grant: &str) -> String {
    format!("doctest_floor = \"0\"\nadmission_approved_through = \"{grant}\"\n")
}

/// Приземление держателем работы `work`, которая снимает право `right` у профиля `profile`
/// (`work done` с путём записи): снятие права — ужесточение, и Dacc-Loosen не нужен.
pub fn land_revocation_with_paths(repo: &TempRepo, work: &str, profile: &str, right: &str) -> Run {
    set_right_to(repo, profile, right, false);
    repo.tool_env(
        &[
            "work",
            "done",
            work,
            "-m",
            "[CHORE](cli): право снято",
            "--",
            &format!("doc/admission/{profile}.rs"),
        ],
        &[("DACC_EXECUTOR", "a-loosener")],
    )
}

/// Коммит работы `work`: профиль a-nolanding получает право landing, а в запись a-boris
/// дописана строка-комментарий. Запись a-boris этим коммитом тронута, и права её не меняются.
pub fn grant_and_touch(repo: &TempRepo, work: &str) -> String {
    set_right(repo, "a-nolanding", "landing");
    let path = "doc/admission/a-boris.rs";
    let record = std::fs::read_to_string(repo.path(path)).expect("запись профиля");
    repo.write(path, &format!("// правка\n{record}"));
    repo.git(&["add", "--", path, "doc/admission/a-nolanding.rs"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): право профилю",
        "-m",
        &format!("Dacc-Work: {work}\n{LOOSEN}"),
    ]);
    head(repo)
}

/// Коммит работы `work` со строкой `dacc.allow`: ослабление храповика, которое приземляет
/// приземление работы.
pub fn allow_commit(repo: &TempRepo, work: &str) -> String {
    repo.write("dacc.allow", "r-file-size\tsrc/big.rs\t600\tw-001\n");
    repo.git(&["add", "--", "dacc.allow"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): долг",
        "-m",
        &format!("Dacc-Work: {work}\n{LOOSEN}"),
    ]);
    head(repo)
}

/// Текст `was` в файле `path` рабочего дерева заменён на `now`; `was` в файле обязан быть.
pub fn replace_in(repo: &TempRepo, path: &str, was: &str, now: &str) {
    let text = std::fs::read_to_string(repo.path(path)).expect("файл");
    assert!(text.contains(was), "{text}");
    repo.write(path, &text.replacen(was, now, 1));
}

/// Коммит всего рабочего дерева работы `work` мимо хука (имена записей, которые хук не принял бы);
/// `loosen` добавляет трейлер `Dacc-Loosen`.
pub fn commit_all(repo: &TempRepo, subject: &str, work: &str, loosen: bool) -> String {
    repo.git(&["add", "-A"]);
    let trailers = if loosen {
        format!("Dacc-Work: {work}\n{LOOSEN}")
    } else {
        format!("Dacc-Work: {work}")
    };
    repo.git(&[
        "commit",
        "-q",
        "--no-verify",
        "-m",
        subject,
        "-m",
        &trailers,
    ]);
    head(repo)
}

/// Приземление работы `work` профилем `executor` без ослабления: файл `note.txt` приземляется
/// `work done` с путём.
pub fn plain_done(repo: &TempRepo, work: &str, executor: &str) -> Run {
    repo.write("note.txt", "заметка\n");
    repo.tool_env(
        &[
            "work",
            "done",
            work,
            "-m",
            "[CHORE](cli): заметка",
            "--",
            "note.txt",
        ],
        &[("DACC_EXECUTOR", executor)],
    )
}

/// Приземление держателем работы `work` с одним путём `path`: `work done` с путём записи
/// допуска, выдача в записи судится ручкой и несёт `Dacc-Loosen`.
pub fn land_record(repo: &TempRepo, work: &str, path: &str) -> Run {
    repo.tool_env(
        &[
            "work",
            "done",
            work,
            "-m",
            "[CHORE](cli): право профилю",
            "--trailer",
            LOOSEN,
            "--",
            path,
        ],
        &[("DACC_EXECUTOR", "a-loosener")],
    )
}

/// Файл `dacc.allow`, который оставил отказанный `loosen_done`, убран из рабочего дерева.
pub fn drop_allow(repo: &TempRepo) {
    let _ = std::fs::remove_file(repo.path("dacc.allow"));
}
