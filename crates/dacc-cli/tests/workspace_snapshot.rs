//! Снимок рабочего пространства (решение 56, работа w-workspace-snapshot):
//! `cargo dacc emit workspace` пишет `doc/workspace.tsv` по `cargo metadata` и
//! манифестам членов, `--check` сверяет свежесть, а калитка исполняет ту же
//! сверку отдельным шагом.

mod common;

use common::TempRepo;

/// Первая строка снимка — комментарий о порождении.
const HEADER: &str = "# порождено cargo dacc emit workspace — не править\n";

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
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lints]\nworkspace = true\n\n[dependencies]\nbeta = { path = \"../beta\" }\n",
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
/// поля — имя, каталог, корень цели, линты, build-скрипт, внутренние зависимости.
#[test]
fn emit_workspace_writes_the_snapshot_of_the_members() {
    let repo = workspace_repo("workspace-snapshot-write");
    let run = repo.tool(&["emit", "workspace"]);
    assert_eq!(run.code, 0, "{}", run.output());
    let expected = format!(
        "{HEADER}alpha\tcrates/alpha\tsrc/lib.rs\tlints=workspace\tbuild=no\tdeps=beta\n\
         beta\tcrates/beta\tsrc/lib.rs\tlints=own\tbuild=yes\tdeps=\n"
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
    assert!(
        snapshot(&repo).contains("gamma\tcrates/gamma\tsrc/main.rs\tlints=none\tbuild=no\tdeps=\n")
    );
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
