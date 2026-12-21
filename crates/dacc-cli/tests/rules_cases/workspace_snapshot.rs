//! Снимок рабочего пространства (решение 56, работа w-workspace-snapshot):
//! `cargo dacc emit workspace` пишет `doc/workspace.tsv` по `cargo metadata` и
//! манифестам членов, `--check` сверяет свежесть, а калитка исполняет ту же
//! сверку отдельным шагом.
#![expect(clippy::expect_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::TempRepo;

/// Заголовок снимка: комментарий о порождении и описание формата, в том числе
/// вида зависимости.
const HEADER: &str = "# порождено cargo dacc emit workspace — не править\n\
# поля через табуляцию: имя, каталог, корень цели, lints=<workspace|own|none>, build=<yes|no>, deps=<список>, ext=<список>, publish=<yes|no>\n\
# deps= — зависимости от членов этого же пространства через запятую, каждая <имя>:<вид>; вид — normal, build или dev\n\
# ext= — сторонние прямые зависимости любого вида через запятую, каждая <имя>:<вид>:<источник>; источник — registry, git или path\n\
# зависимость, объявленная в нескольких видах, — по записи на вид; порядок: имя, затем normal, build, dev\n\
# publish= — публикуется ли член: no при publish = false в Cargo.toml, иначе yes; по нему скан вычисляет, входит ли сторонний пакет в продукт\n";

/// Снимок прежнего формата (до решения 68): одна строка заголовка, зависимости
/// без вида. Так выглядел вывод генератора для `workspace_repo`.
const OLD_FORMAT: &str = "# порождено cargo dacc emit workspace — не править\n\
    alpha\tcrates/alpha\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=beta\n\
    beta\tcrates/beta\tsrc/lib.rs\tlints=own\tbuild=yes\tdeps=\n";

/// Рабочее пространство из двух членов: `alpha` наследует линты и зависит от
/// `beta`; у `beta` собственные линты, build-скрипт и два корня цели (lib и bin).
fn workspace_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\n",
    );
    repo.write(
        "crates/alpha/Cargo.toml",
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n[lints]\nworkspace = true\n\n[dependencies]\nbeta = { path = \"../beta\" }\n",
    );
    repo.write("crates/alpha/src/lib.rs", "//! Alpha.\n");
    repo.write(
        "crates/beta/Cargo.toml",
        "[package]\nname = \"beta\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lints.rust]\nunsafe_code = \"forbid\"\n",
    );
    repo.write("crates/beta/build.rs", "fn main() {}\n");
    repo.write("crates/beta/src/lib.rs", "//! Beta.\n");
    repo.write("crates/beta/src/main.rs", "fn main() {}\n");
    repo
}

fn snapshot(repo: &TempRepo) -> String {
    std::fs::read_to_string(repo.path("doc/workspace.tsv")).expect("снимок записан")
}

/// Формат раздела 8: комментарий, затем по строке на члена, по пути каталога;
/// поля — имя, каталог, корень цели, линты, build-скрипт, внутренние зависимости, сторонние
/// зависимости и признак публикации (`publish = false` у `alpha` — `no`, без него у `beta` — `yes`).
#[test]
fn emit_workspace_writes_the_snapshot_of_the_members() {
    let repo = workspace_repo("workspace-snapshot-write");
    let run = repo.tool(&["emit", "workspace"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let expected = format!(
        "{HEADER}alpha\tcrates/alpha\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=beta:normal\text=\tpublish=no\n\
         beta\tcrates/beta\tsrc/lib.rs\tlints=own\tbuild=yes\tdeps=\text=\tpublish=yes\n"
    );
    assert_eq!(snapshot(&repo), expected);
}

/// Порождение детерминировано: повторный запуск оставляет тот же файл.
#[test]
fn emit_workspace_is_idempotent() {
    let repo = workspace_repo("workspace-snapshot-idempotent");
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    let first = snapshot(&repo);
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    assert_eq!(first, snapshot(&repo), "повторный emit переписал снимок");
}

/// Свежий снимок проходит `--check`; новый член и смена линтов члена делают
/// его устаревшим, и отказ несёт стабильный код.
#[test]
fn emit_workspace_check_refuses_a_stale_snapshot() {
    let repo = workspace_repo("workspace-snapshot-check");
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    let fresh = repo.tool(&["emit", "workspace", "--check"]);
    assert_eq!(fresh.code, 0, "{}", fresh.output());

    repo.write(
        "crates/gamma/Cargo.toml",
        "[package]\nname = \"gamma\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("crates/gamma/src/main.rs", "fn main() {}\n");
    let added = repo.tool(&["emit", "workspace", "--check"]);
    assert_eq!(added.code, 1, "{}", added.output());
    assert!(
        added.output().contains("workspace-stale"),
        "{}",
        added.output()
    );
    let json = repo.tool(&["emit", "workspace", "--check", "--format", "json"]);
    assert!(
        json.stdout.contains("\"code\": \"workspace-stale\""),
        "{}",
        json.output()
    );

    // Обновлённый снимок снова свеж, а потом смена линтов члена его старит.
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    assert!(snapshot(&repo).contains(
        "gamma\tcrates/gamma\tsrc/main.rs\tlints=none\tbuild=no\tdeps=\text=\tpublish=yes\n"
    ));
    assert_eq!(repo.tool(&["emit", "workspace", "--check"]).code, 0);
    repo.write(
        "crates/alpha/Cargo.toml",
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nbeta = { path = \"../beta\" }\n",
    );
    let relaxed = repo.tool(&["emit", "workspace", "--check"]);
    assert_eq!(relaxed.code, 1, "{}", relaxed.output());
    assert!(
        relaxed.output().contains("workspace-stale"),
        "{}",
        relaxed.output()
    );
}

/// Калитка сверяет снимок со свежим порождением тем же кодом, что `--check`.
#[test]
fn the_gate_refuses_a_stale_workspace_snapshot() {
    let repo = workspace_repo("workspace-snapshot-gate-stale");
    repo.write("doc/workspace.tsv", &format!("{HEADER}устарело\n"));
    let run = repo.tool(&["gate"]);
    assert_eq!(run.code, 1, "{}", run.output());
    assert!(
        run.verdict().starts_with("GATE FAIL: workspace"),
        "{}",
        run.output()
    );
}

/// Свежий снимок калитку не останавливает.
#[test]
fn the_gate_goes_on_after_a_fresh_workspace_snapshot() {
    let repo = workspace_repo("workspace-snapshot-gate-fresh");
    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    let run = repo.tool(&["gate"]);
    assert!(
        !run.verdict().starts_with("GATE FAIL: workspace"),
        "{}",
        run.output()
    );
}

/// Нет снимка — у шага нет предмета: он называется невыполненным.
#[test]
fn a_missing_snapshot_is_a_skipped_gate_step() {
    let repo = workspace_repo("workspace-snapshot-gate-missing");
    let run = repo.tool(&["gate"]);
    assert!(
        run.stdout.contains("workspace: no doc/workspace.tsv"),
        "{}",
        run.output()
    );
    assert!(
        !run.verdict().starts_with("GATE FAIL: workspace"),
        "{}",
        run.output()
    );
}

/// Рабочее пространство с зависимостями всех трёх видов. `app` зависит от
/// `core-lib` как обычной и как dev-зависимостью (две записи), от `codegen`
/// при сборке и от `helper` только в тестах. Сторонние прямые: `serde` обычная и
/// dev, `cc` build, `rand` dev (реестр), `gitdep` (git), `outside` (путь вне членов).
fn kinds_repo(name: &str) -> TempRepo {
    let repo = TempRepo::new(name);
    repo.write(
        "Cargo.toml",
        "[workspace]\nresolver = \"2\"\nmembers = [\"crates/*\"]\n",
    );
    repo.write(
        "crates/app/Cargo.toml",
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
         [dependencies]\ncore-lib = { path = \"../core-lib\" }\nserde = \"1\"\n\
         gitdep = { git = \"https://example.invalid/gitdep.git\" }\n\n\
         [build-dependencies]\ncodegen = { path = \"../codegen\" }\ncc = \"1\"\n\n\
         [dev-dependencies]\ncore-lib = { path = \"../core-lib\" }\nhelper = { path = \"../helper\" }\n\
         rand = \"0.8\"\nserde = \"1\"\noutside = { path = \"../../../outside\" }\n",
    );
    // Пакет вне членов: путевая зависимость, которая не член пространства.
    repo.write(
        "../outside/Cargo.toml",
        "[package]\nname = \"outside\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    repo.write("../outside/src/lib.rs", "//! Outside.\n");
    repo.write("crates/app/build.rs", "fn main() {}\n");
    repo.write("crates/app/src/lib.rs", "//! App.\n");
    // `helper` публикуется в названный реестр: непустой список `publish` — это «да».
    for (member, publish) in [
        ("codegen", ""),
        ("core-lib", ""),
        ("helper", "publish = [\"private\"]\n"),
    ] {
        repo.write(
            &format!("crates/{member}/Cargo.toml"),
            &format!(
                "[package]\nname = \"{member}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n{publish}"
            ),
        );
        repo.write(&format!("crates/{member}/src/lib.rs"), "//! Member.\n");
    }
    repo
}

/// Снимок называет вид каждой зависимости: обычная, build и dev; зависимость
/// двух видов — две записи; порядок — имя, затем normal, build, dev. Сторонние
/// прямые зависимости любого вида идут в `ext=` с классом источника: реестр,
/// git и путь вне членов.
#[test]
fn emit_workspace_names_the_kind_of_every_dependency() {
    let repo = kinds_repo("workspace-snapshot-dep-kinds");
    let run = repo.tool(&["emit", "workspace"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let expected = format!(
        "{HEADER}app\tcrates/app\tsrc/lib.rs\tlints=none\tbuild=yes\tdeps=codegen:build,core-lib:normal,core-lib:dev,helper:dev\
         \text=cc:build:registry,gitdep:normal:git,outside:dev:path,rand:dev:registry,serde:normal:registry,serde:dev:registry\tpublish=yes\n\
         codegen\tcrates/codegen\tsrc/lib.rs\tlints=none\tbuild=no\tdeps=\text=\tpublish=yes\n\
         core-lib\tcrates/core-lib\tsrc/lib.rs\tlints=none\tbuild=no\tdeps=\text=\tpublish=yes\n\
         helper\tcrates/helper\tsrc/lib.rs\tlints=none\tbuild=no\tdeps=\text=\tpublish=yes\n"
    );
    assert_eq!(snapshot(&repo), expected);
    let check = repo.tool(&["emit", "workspace", "--check"]);
    assert_eq!(check.code, 0, "{}", check.output());
}

/// Сквозная сверка: снимок, который пишет `emit workspace` (классы registry, git и path, признак
/// публикации), читает скан реестра. Записи `third_party!` на все пять сторонних пакетов и
/// `component!` на четыре члена — сборка проходит; убрать запись пакета git или пути — отказ с
/// именем пакета, значит, скан прочёл и эти пакеты, а не пропустил их. «В продукте» записей скан
/// вычисляет по `publish=` из настоящих метаданных: normal у публикуемого — `Yes`, build — `Indirect`,
/// dev — `No`; с `publish = false` у `app` те же записи отказывают. Сам класс источника тест не
/// сравнивает: он нужен только тому, что по нему судит полноту. Тест лежит здесь, а не в dacc-scan:
/// тому нужен настоящий вывод `cargo metadata`, а не рукописный снимок.
#[test]
fn the_scan_reads_the_source_classes_the_emitter_wrote() {
    let repo = kinds_repo("workspace-snapshot-scan");
    let run = repo.tool(&["emit", "workspace"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let registry = repo.path("reg");
    for dir in [
        "adr",
        "rfc",
        "thrust",
        "slice",
        "work",
        "obligation",
        "limitation",
        "upgrade",
        "invariant",
        "review",
        "guarantee",
        "level",
        "admission",
        "journal",
        "component",
    ] {
        std::fs::create_dir_all(registry.join(dir)).expect("каталог создан");
    }
    std::fs::create_dir_all(repo.path("out")).expect("каталог порождения создан");
    std::fs::copy(
        repo.path("doc/workspace.tsv"),
        registry.join("workspace.tsv"),
    )
    .expect("снимок скопирован");
    repo.write(
        "reg/adr/adr-direct-plan.rs",
        "dacc_knowledge::adr!(status: DocStatus::Active,);",
    );
    for member in ["app", "codegen", "core_lib", "helper"] {
        let slug = member.replace('_', "-");
        repo.write(
            &format!("reg/component/c-{slug}.rs"),
            &format!(
                "dacc_work::component!(\"c-{slug}\",\n    member: crate::workspace::{member},\n    \
                 subsystem: taxon!(Subsystem, Scan),\n    owner: taxon!(Team, Core),\n    \
                 rules: RulesEntry::Macro,\n);\n"
            ),
        );
    }
    // Пакет, «в продукте» и текст записи: normal у публикуемого `app` — Yes, build — Indirect, dev — No.
    let packages = [
        ("cc", "Indirect"),
        ("gitdep", "Yes"),
        ("outside", "No"),
        ("rand", "No"),
        ("serde", "Yes"),
    ];
    let write_record = |package: &str, in_product: &str| {
        repo.write(
            &format!("reg/third_party/tp-{package}.rs"),
            &format!(
                "dacc_work::third_party!(\"tp-{package}\",\n    title: NonEmptyStr::new(\"x\"),\n    \
                 package: NonEmptyStr::new(\"{package}\"),\n    in_product: Rating::{in_product},\n    \
                 attack_surface: Rating::No,\n    security_function: Rating::No,\n    \
                 rationale: NonEmptyStr::new(\"y\"),\n);\n"
            ),
        );
    };
    for (package, in_product) in packages {
        write_record(package, in_product);
    }
    let scan = || dacc_scan::emit_registry(&registry, &[], &repo.path("out"));
    scan().expect("полный набор записей принят");
    for (package, in_product) in [("gitdep", "Yes"), ("outside", "No")] {
        std::fs::remove_file(registry.join(format!("third_party/tp-{package}.rs")))
            .expect("запись убрана");
        let error = scan()
            .expect_err("без записи сверка отказывает")
            .to_string();
        assert!(
            error.contains(&format!("package {package} (a direct dependency of app)")),
            "{error}"
        );
        // Запись вернулась: следующий пакет судится сам по себе.
        write_record(package, in_product);
    }
    // `app` перестаёт публиковаться: ни одна сторонняя зависимость не входит в продукт.
    let manifest = std::fs::read_to_string(repo.path("crates/app/Cargo.toml")).expect("манифест");
    repo.write(
        "crates/app/Cargo.toml",
        &manifest.replace(
            "edition = \"2021\"\n",
            "edition = \"2021\"\npublish = false\n",
        ),
    );
    let again = repo.tool(&["emit", "workspace"]);
    assert_eq!(again.code, 0, "{}", again.output());
    std::fs::copy(
        repo.path("doc/workspace.tsv"),
        registry.join("workspace.tsv"),
    )
    .expect("снимок скопирован");
    let error = scan()
        .expect_err("запись, не совпавшая со снимком, отказывает")
        .to_string();
    assert!(error.contains("Rating::No"), "{error}");
    assert!(error.contains("app depends on"), "{error}");
    assert!(error.contains("not published"), "{error}");
}

/// Снимок прежнего формата читается как устаревший, а не как нечитаемый: и
/// `--check`, и калитка называют лечение `cargo dacc emit workspace`, а
/// порождение переводит файл в новый формат.
#[test]
fn an_old_format_snapshot_is_stale_and_names_the_fix() {
    let repo = workspace_repo("workspace-snapshot-old-format");
    repo.write("doc/workspace.tsv", OLD_FORMAT);

    let check = repo.tool(&["emit", "workspace", "--check"]);
    assert_eq!(check.code, 1, "{}", check.output());
    assert!(
        check.output().contains("workspace-stale"),
        "{}",
        check.output()
    );
    assert!(
        check
            .output()
            .contains("is stale: run cargo dacc emit workspace"),
        "{}",
        check.output()
    );

    let gate = repo.tool(&["gate"]);
    assert_eq!(gate.code, 1, "{}", gate.output());
    assert!(
        gate.verdict().starts_with("GATE FAIL: workspace"),
        "{}",
        gate.output()
    );
    assert!(
        gate.verdict().contains("run cargo dacc emit workspace")
            && gate.verdict().ends_with("[workspace-stale]"),
        "{}",
        gate.output()
    );

    assert_eq!(repo.tool(&["emit", "workspace"]).code, 0);
    assert!(snapshot(&repo).contains("deps=beta:normal\text=\tpublish=no\n"));
    assert_eq!(repo.tool(&["emit", "workspace", "--check"]).code, 0);
}
