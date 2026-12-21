//! Ослабление храповика — названный переход (ADR-2026-061, работа
//! w-loosen-detect): коммит, который поднимает предел, дописывает долг,
//! убирает вызов `check_crate!(`, освобождает компонент или снижает пол атак,
//! несёт трейлер `Dacc-Loosen` с причиной. Правило держат оба пути — команда
//! commit (хук commit-msg по индексу) и `msg-check --range` по истории;
//! ужесточение трейлера не требует.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 12 мест на 2026-12-15")]

use crate::common;

use common::{Run, TempRepo};

const TAXONOMY: &str = "dacc_core::declare_taxonomy! {\n    Subsystem => [Cli],\n}\n";
const WORK: &str = "dacc_work::work!(\"w-dec\",\n    title: NonEmptyStr::new(\"Решение\"),\n    origin: WorkOrigin::Decision { adr: crate::adr::a_x },\n);\n";

const HEADER: &str = "# порождено cargo dacc emit rules — не править\n";

/// Правила: размер файла и число `pub mod`.
fn rules(limit: usize, with_pub: bool) -> String {
    let mut text = format!("{HEADER}r-file-size\tfile-lines\tlimit={limit},test_limit=1000\n");
    if with_pub {
        text.push_str("r-pub\tpub-mod-count\tmax=22\n");
    }
    text
}

/// Список исключений крейта `a`: один известный долг в `measure` строк.
fn allow(measure: usize) -> String {
    format!("{HEADER}r-file-size\tsrc/big.rs\t{measure}\tw-dec\n")
}

/// Запись компонента члена `member`; `rules` — значение поля.
fn component(member: &str, rules: &str) -> String {
    format!(
        "dacc_work::component!(\"c-{member}\",\n    member: crate::workspace::{member},\n    subsystem: taxon!(Subsystem, Cli),\n    owner: taxon!(Team, Core),\n    rules: {rules},\n);\n"
    )
}

/// Права профиля допуска в порядке записи: авторство, приземление,
/// необратимое исполнение, loosen.
const RIGHTS: [&str; 4] = ["authorship", "landing", "irreversible", "loosen"];

/// Запись профиля допуска `id`; `held` — какие из четырёх прав выданы.
fn admission(id: &str, held: [bool; 4]) -> String {
    let mut rights = String::new();
    for (name, held) in RIGHTS.iter().zip(held) {
        rights.extend([
            "        ",
            name,
            ": ",
            if held { "true" } else { "false" },
            ",\n",
        ]);
    }
    format!(
        "dacc_work::admission!(\"{id}\",\n    identity: Identity::Agent {{\n        name: NonEmptyStr::new(\"Агент\"),\n        model: NonEmptyStr::new(\"m\"),\n    }},\n    rights: Rights {{\n{rights}    }},\n);\n"
    )
}

const EXEMPT: &str =
    "RulesEntry::Exempt {\n        reason: NonEmptyStr::new(\"not wired yet\"),\n    }";
const WITH_CALL: &str = "//! Член.\ndacc::check_crate!();\n";
const WITHOUT_CALL: &str = "//! Член.\n";

fn lock(version: &str) -> String {
    format!("version = 4\n\n[[package]]\nname = \"dacc-work\"\nversion = \"{version}\"\n")
}

fn floor(value: usize) -> String {
    format!("doctest_floor = \"{value}\"\n")
}

/// Репозиторий-основа: правила, долг члена `a` (мера 600), член `a` с вызовом
/// макроса и компонентом Macro, член `b` без вызова и с освобождением, пол 47,
/// Cargo.lock с dacc-work 1.0.0. Основа коммитится через хук commit-msg.
fn base(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", &lock("1.0.0"));
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", &floor(47));
    repo.write("dacc.rules", &rules(500, true));
    repo.write("crates/a/dacc.allow", &allow(600));
    repo.write("crates/a/src/lib.rs", WITH_CALL);
    repo.write("crates/b/src/lib.rs", WITHOUT_CALL);
    repo.write(
        "doc/workspace.tsv",
        "# порождено cargo dacc emit workspace — не править\na\tcrates/a\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\nb\tcrates/b\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=\n",
    );
    repo.write("doc/component/c-a.rs", &component("a", "RulesEntry::Macro"));
    repo.write("doc/component/c-b.rs", &component("b", EXEMPT));
    repo.write("doc/admission/a-x.rs", &admission("a-x", [false; 4]));
    repo.write("doc/admission/a-y.rs", &admission("a-y", [true; 4]));
    repo.executable(
        "hooks/commit-msg",
        &format!("#!/bin/sh\nexec '{}' hook commit-msg \"$1\"\n", common::BIN),
    );
    repo.git(&["config", "core.hooksPath", "hooks"]);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): база",
        "-m",
        "Dacc-Work: w-dec",
    ]);
    repo
}

fn message(trailer: Option<&str>) -> String {
    let extra = trailer.map(|t| format!("{t}\n")).unwrap_or_default();
    format!("[FEAT](cli): изменение\n\nDacc-Work: w-dec\n{extra}")
}

/// Путь команды commit: хук проверяет индекс.
fn commit(repo: &TempRepo, trailer: Option<&str>, paths: &[&str]) -> Run {
    let file = repo.outside("message.txt", &message(trailer));
    let mut args = vec![
        "commit",
        "--no-regen",
        "-F",
        file.to_str().expect("путь в UTF-8"),
        "--",
    ];
    args.extend_from_slice(paths);
    repo.tool(&args)
}

/// Путь мимо хука, который проверяет CI по диапазону.
fn commit_raw(repo: &TempRepo, trailer: Option<&str>) {
    repo.git(&["add", "-A"]);
    repo.git(&["commit", "-q", "--no-verify", "-m", &message(trailer)]);
}

fn head(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "HEAD"]).trim().to_owned()
}

fn range(repo: &TempRepo, base: &str) -> Run {
    repo.tool(&["msg-check", "--range", &format!("{base}..HEAD")])
}

/// Ослабление отказывается без трейлера и с пустой причиной, принимается с
/// причиной — оба пути. `knob` — название ручки, `names` — что отказ называет.
fn loosening(name: &str, change: &[(&str, String)], knob: &str, names: &[&str]) {
    refused_without_the_trailer(name, change, knob, names);
    range_refuses(name, change, knob, names);
    range_accepts_the_stated(name, change);
}

/// Путь commit: отказ без трейлера и с пустой причиной, коммит с причиной.
fn refused_without_the_trailer(name: &str, change: &[(&str, String)], knob: &str, names: &[&str]) {
    let paths: Vec<&str> = change.iter().map(|(path, _)| *path).collect();

    let repo = base(&format!("{name}-hook"));
    let before = head(&repo);
    for (path, text) in change {
        repo.write(path, text);
    }
    for trailer in [None, Some("Dacc-Loosen:"), Some("Dacc-Loosen:   ")] {
        let run = commit(&repo, trailer, &paths);
        assert_eq!(run.code, 4, "{trailer:?}: {}", run.output());
        let out = run.output();
        assert!(out.contains("loosening-unstated"), "{out}");
        assert!(out.contains(knob), "{out}");
        for named in names {
            assert!(out.contains(named), "{named}: {out}");
        }
        assert_eq!(head(&repo), before, "коммит создан");
    }
    let run = commit(&repo, Some("Dacc-Loosen: осознанное решение"), &paths);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_ne!(head(&repo), before, "коммит не создан");
}

/// Путь msg-check --range: коммит без трейлера отказан.
fn range_refuses(name: &str, change: &[(&str, String)], knob: &str, names: &[&str]) {
    let repo = base(&format!("{name}-range"));
    let before = head(&repo);
    for (path, text) in change {
        repo.write(path, text);
    }
    commit_raw(&repo, None);
    let run = range(&repo, &before);
    assert_eq!(run.code, 1, "{}", run.output());
    assert_eq!(
        run.verdict(),
        "MSG-CHECK REFUSED: 1 of 1",
        "{}",
        run.output()
    );
    assert!(
        run.stderr.contains("loosening-unstated"),
        "{}",
        run.output()
    );
    assert!(run.stderr.contains(knob), "{}", run.output());
    for named in names {
        assert!(run.stderr.contains(named), "{named}: {}", run.output());
    }
}

/// Путь msg-check --range: коммит с причиной принят.
fn range_accepts_the_stated(name: &str, change: &[(&str, String)]) {
    let repo = base(&format!("{name}-range-stated"));
    let before = head(&repo);
    for (path, text) in change {
        repo.write(path, text);
    }
    commit_raw(&repo, Some("Dacc-Loosen: осознанное решение"));
    let run = range(&repo, &before);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "MSG-CHECK OK (1)", "{}", run.output());
}

/// Ужесточение принимается без трейлера — оба пути.
fn tightening(name: &str, change: &[(&str, String)]) {
    let paths: Vec<&str> = change.iter().map(|(path, _)| *path).collect();

    let repo = base(&format!("{name}-hook"));
    let before = head(&repo);
    for (path, text) in change {
        repo.write(path, text);
    }
    let run = commit(&repo, None, &paths);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_ne!(head(&repo), before, "коммит не создан");

    let repo = base(&format!("{name}-range"));
    let before = head(&repo);
    for (path, text) in change {
        repo.write(path, text);
    }
    commit_raw(&repo, None);
    let run = range(&repo, &before);
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(run.verdict(), "MSG-CHECK OK (1)", "{}", run.output());
}

fn one(path: &'static str, text: String) -> Vec<(&'static str, String)> {
    vec![(path, text)]
}

#[test]
fn an_added_allow_line_is_a_loosening() {
    let both = format!("{}r-file-size\tsrc/new.rs\t510\tw-dec\n", allow(600));
    loosening(
        "loosen-allow-added",
        &one("crates/a/dacc.allow", both),
        "dacc.allow entry added",
        &["crates/a/dacc.allow", "r-file-size", "src/new.rs"],
    );
    // Новый файл списка (член без него) — тоже новая запись.
    loosening(
        "loosen-allow-file",
        &one("crates/b/dacc.allow", allow(520)),
        "dacc.allow entry added",
        &["crates/b/dacc.allow"],
    );
    tightening(
        "tighten-allow-removed",
        &one("crates/a/dacc.allow", HEADER.to_owned()),
    );
}

#[test]
fn a_raised_allow_measure_is_a_loosening() {
    loosening(
        "loosen-allow-measure",
        &one("crates/a/dacc.allow", allow(700)),
        "dacc.allow measure raised",
        &["crates/a/dacc.allow", "src/big.rs", "600", "700"],
    );
    tightening(
        "tighten-allow-measure",
        &one("crates/a/dacc.allow", allow(550)),
    );
}

#[test]
fn a_raised_rule_limit_is_a_loosening() {
    loosening(
        "loosen-rule-limit",
        &one("dacc.rules", rules(600, true)),
        "dacc.rules limit raised",
        &["r-file-size", "limit", "500", "600"],
    );
    tightening("tighten-rule-limit", &one("dacc.rules", rules(400, true)));
}

#[test]
fn a_removed_rule_line_is_a_loosening() {
    loosening(
        "loosen-rule-removed",
        &one("dacc.rules", rules(500, false)),
        "dacc.rules rule removed",
        &["r-pub"],
    );
    let more = format!("{}r-no-mod\tno-mod-rs\n", rules(500, true));
    tightening("tighten-rule-added", &one("dacc.rules", more));
}

#[test]
fn a_removed_check_crate_call_is_a_loosening() {
    // Вызов, переведённый в комментарий, вызовом не считается.
    loosening(
        "loosen-call-removed",
        &one(
            "crates/a/src/lib.rs",
            "//! Член.\n// dacc::check_crate!();\n".to_owned(),
        ),
        "check_crate!( removed",
        &["crates/a/src/lib.rs"],
    );
    tightening(
        "tighten-call-added",
        &one("crates/b/src/lib.rs", WITH_CALL.to_owned()),
    );
}

#[test]
fn a_component_switched_to_exempt_is_a_loosening() {
    loosening(
        "loosen-component-exempt",
        &one("doc/component/c-a.rs", component("a", EXEMPT)),
        "component exempted",
        &["doc/component/c-a.rs"],
    );
    tightening(
        "tighten-component-macro",
        &one("doc/component/c-b.rs", component("b", "RulesEntry::Macro")),
    );
}

#[test]
fn a_lowered_doctest_floor_is_a_loosening() {
    loosening(
        "loosen-floor",
        &one("dacc.toml", floor(40)),
        "doctest_floor lowered",
        &["47", "40"],
    );
    tightening("tighten-floor", &one("dacc.toml", floor(50)));
}

/// Право профиля, ставшее true, — ручка по каждому праву отдельно: профиль не
/// выдаёт себе права обычным коммитом (l-admission-self-grant).
#[test]
fn a_widened_admission_right_is_a_loosening() {
    for (index, right) in RIGHTS.iter().enumerate() {
        let mut held = [false; 4];
        held[index] = true;
        loosening(
            &format!("loosen-admission-{right}"),
            &one("doc/admission/a-x.rs", admission("a-x", held)),
            &format!("admission a-x: {right}"),
            &["doc/admission/a-x.rs"],
        );
    }
}

/// Новый профиль с любым правом — расширение; без прав — нет.
#[test]
fn a_new_admission_with_rights_is_a_loosening() {
    for (index, right) in RIGHTS.iter().enumerate() {
        let mut held = [false; 4];
        held[index] = true;
        loosening(
            &format!("loosen-admission-new-{right}"),
            &one("doc/admission/a-new.rs", admission("a-new", held)),
            &format!("admission a-new: {right}"),
            &["doc/admission/a-new.rs"],
        );
    }
    tightening(
        "tighten-admission-new-bare",
        &one("doc/admission/a-new.rs", admission("a-new", [false; 4])),
    );
}

/// Право, ставшее false, и удалённый профиль — ужесточение.
#[test]
fn a_narrowed_admission_right_is_a_tightening() {
    tightening(
        "tighten-admission-loosen",
        &one(
            "doc/admission/a-y.rs",
            admission("a-y", [true, true, true, false]),
        ),
    );
    tightening(
        "tighten-admission-all",
        &one("doc/admission/a-y.rs", admission("a-y", [false; 4])),
    );
}

/// Несколько ручек в одном коммите называются все, одной причиной.
#[test]
fn every_loosened_knob_is_named() {
    let repo = base("loosen-many");
    repo.write("dacc.toml", &floor(40));
    repo.write("dacc.rules", &rules(900, true));
    let run = commit(&repo, None, &["dacc.toml", "dacc.rules"]);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("doctest_floor lowered"), "{out}");
    assert!(out.contains("dacc.rules limit raised"), "{out}");
}

/// Корневой коммит не ослабляет ничего: родителя нет.
#[test]
fn a_root_commit_loosens_nothing() {
    let repo = TempRepo::new("loosen-root");
    repo.write("doc/taxonomy.rs", TAXONOMY);
    repo.write("doc/work/w-dec.rs", WORK);
    repo.write("Cargo.lock", &lock("1.0.0"));
    repo.set_tool_version("1.0.0");
    repo.write("dacc.rules", &rules(500, true));
    repo.write("crates/a/dacc.allow", &allow(600));
    commit_raw(&repo, None);
    let run = repo.tool(&["msg-check", "--range", "HEAD"]);
    assert_eq!(run.code, 0, "{}", run.output());
}

/// Диапазон не судит историю задним числом: коммит, чей Cargo.lock закрепляет
/// dacc-work ниже 1.0.0, правилом не затрагивается; при 1.0.0 тот же переход
/// отказывается. 1.0.0 — версия ввода правила (`version::LOOSENING_SINCE`), она
/// не растёт с выпусками, хотя инструмент уже новее. Создаваемый коммит судится
/// без условий (проверено выше).
#[test]
fn range_judges_only_commits_pinning_the_rule_version() {
    let repo = base("loosen-range-version");
    let before = head(&repo);

    repo.write("Cargo.lock", &lock("0.6.0"));
    repo.set_tool_version("0.6.0");
    repo.write("dacc.toml", &floor(40));
    commit_raw(&repo, None);
    let run = range(&repo, &before);
    assert_eq!(run.code, 0, "{}", run.output());

    let mid = head(&repo);
    repo.write("Cargo.lock", &lock("1.0.0"));
    repo.set_tool_version("1.0.0");
    repo.write("dacc.toml", &floor(30));
    commit_raw(&repo, None);
    let run = range(&repo, &mid);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.stderr.contains("loosening-unstated"),
        "{}",
        run.output()
    );
}

/// Пол, заданный явно, нельзя снять удалением ключа: действует умолчание 20.
/// Первая явная запись при неявном поле родителя ничего не снижает.
#[test]
fn only_an_explicit_floor_can_be_lowered() {
    let repo = base("loosen-floor-key");
    repo.write("dacc.toml", "# пол снят\n");
    let run = commit(&repo, None, &["dacc.toml"]);
    assert_eq!(run.code, 4, "{}", run.output());
    let out = run.output();
    assert!(out.contains("doctest_floor lowered: 47 -> 20"), "{out}");

    let repo = base("loosen-floor-default");
    repo.write("dacc.toml", "# без пола\n");
    commit_raw(&repo, Some("Dacc-Loosen: пол снят"));
    repo.write("dacc.toml", &floor(0));
    let run = commit(&repo, None, &["dacc.toml"]);
    assert_eq!(run.code, 0, "{}", run.output());
}
