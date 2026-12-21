//! Страж висячего снимка ревью (работа w-inflight-content-guard): `cargo dacc
//! commit` коммитит всегда, но когда контент работы уходит коммитом, а снимок
//! ревью `refs/dacc/reviewed/<w>` этой работы висит, ответ называет работу и
//! порядок. Кейс w-cfg-test-stmt: ревью шло по снимку, контент коммитился с
//! трейлером той же работы, и приземление упёрлось в `review-not-durable`.

use crate::common;
use crate::work_support;

use common::{Run, TempRepo};
use work_support::*;

/// Начало строки стража: оба текста называют снимок работы.
const GUARD: &str = "review snapshot of ";

/// Снимок работы: вердикт `SNAPSHOT OK <sha>`.
fn snapshot(repo: &TempRepo, work: &str) {
    let run = repo.tool(&["review", "snapshot", work]);
    assert_eq!(run.code, 0, "{}", run.output());
    assert!(
        run.verdict().starts_with("SNAPSHOT OK "),
        "{}",
        run.output()
    );
}

/// Коммит `paths` с трейлером работы `work`.
fn commit(repo: &TempRepo, work: &str, paths: &[&str]) -> Run {
    let trailer = format!("Dacc-Work: {work}");
    let mut args = vec!["commit", "-m", "[FEAT](cli): правка", "-m", &trailer, "--"];
    args.extend_from_slice(paths);
    let run = repo.tool(&args);
    assert_ok(&run);
    run
}

/// Строка стража в ответе; `None` — молчание.
fn guard_line(run: &Run) -> Option<&str> {
    run.stdout.lines().find(|line| line.contains(GUARD))
}

/// Короткий хэш HEAD, как его печатает коммит.
fn short_head(repo: &TempRepo) -> String {
    repo.git(&["rev-parse", "--short", "HEAD"])
        .trim()
        .to_owned()
}

/// Воспроизведение w-cfg-test-stmt: снимок, затем правка и коммит с другим
/// деревом. Коммит прошёл, строка называет работу, новый снимок и `work done`,
/// а вердикт остался последней строкой.
#[test]
fn a_content_commit_beside_a_hanging_snapshot_warns_about_the_review() {
    let repo = planned_repo("inflight-guard-differs");
    snapshot(&repo, "w-001");
    repo.write("feature.txt", "правка\n");

    let run = commit(&repo, "w-001", &["feature.txt"]);
    let line = guard_line(&run).unwrap_or_default();
    for part in [
        "warning:",
        "w-001",
        "review-not-durable",
        "must name a commit of the history",
        "a new snapshot only helps to read it",
    ] {
        assert!(line.contains(part), "{part}: {}", run.output());
    }
    assert!(
        line.contains(&short_head(&repo)),
        "строка не называет коммит: {}",
        run.output()
    );
    assert!(
        !line.contains("work done"),
        "совет посадки одним коммитом ведёт в отказ: {}",
        run.output()
    );
    assert!(run.verdict().starts_with("COMMIT OK "), "{}", run.output());
    // Строка стоит перед `next:`, а вердикт остаётся последним.
    let at = |needle: &str| run.stdout.lines().position(|l| l.starts_with(needle));
    let (guard, next) = (at("warning:"), at("next:"));
    assert!(
        guard.is_some() && next.is_some() && guard < next,
        "{}",
        run.output()
    );
}

/// Снимок и коммит одного дерева: строка просит назвать в ревью этот коммит.
#[test]
fn a_commit_of_the_very_tree_of_the_snapshot_asks_to_name_the_commit() {
    let repo = planned_repo("inflight-guard-same");
    repo.write("feature.txt", "правка\n");
    snapshot(&repo, "w-001");

    let run = commit(&repo, "w-001", &["feature.txt"]);
    let line = guard_line(&run).unwrap_or_default();
    let sha = short_head(&repo);
    assert!(
        line.contains(&format!("must name {sha}")) && line.contains("w-001"),
        "{}",
        run.output()
    );
    assert!(line.starts_with("note:"), "{}", run.output());
}

/// Прощения те же, что у привязки проверки: деревья различаются только порождённым
/// файлом (`AGENTS.md`) — это то же дерево, и строка просит назвать коммит.
#[test]
fn a_difference_only_in_a_generated_file_is_the_same_tree() {
    let repo = planned_repo("inflight-guard-forgiven");
    repo.write("feature.txt", "правка\n");
    repo.write("AGENTS.md", "порождённое\n");
    snapshot(&repo, "w-001");

    let run = commit(&repo, "w-001", &["feature.txt"]);
    let line = guard_line(&run).unwrap_or_default();
    assert!(line.starts_with("note:"), "{}", run.output());
}

/// Коммит записи проверки с трейлером работы при висящем снимке: запись
/// появляется после коммита, который называет, и страж молчит.
#[test]
fn a_review_record_commit_beside_a_snapshot_is_silent() {
    let repo = planned_repo("inflight-guard-review-record");
    snapshot(&repo, "w-001");
    repo.write("doc/review/v-001.rs", "// запись проверки\n");

    let run = commit(&repo, "w-001", &["doc/review/v-001.rs"]);
    assert_eq!(guard_line(&run), None, "{}", run.output());
}

/// Без снимка и со снимком другой работы страж молчит: законный поток
/// «коммиты с трейлером работы и ревью по коммиту».
#[test]
fn without_a_snapshot_of_the_work_the_guard_is_silent() {
    let repo = planned_repo("inflight-guard-silent");
    repo.write("one.txt", "раз\n");
    let without = commit(&repo, "w-001", &["one.txt"]);
    assert_eq!(guard_line(&without), None, "{}", without.output());

    snapshot(&repo, "w-002");
    repo.write("two.txt", "два\n");
    let other = commit(&repo, "w-001", &["two.txt"]);
    assert_eq!(guard_line(&other), None, "{}", other.output());
}

/// Коммит только плановых записей и коммит журнала при висящем снимке не
/// контент: страж молчит.
#[test]
fn a_planning_commit_and_a_journal_commit_beside_a_snapshot_are_silent() {
    let repo = planned_repo("inflight-guard-kinds");
    snapshot(&repo, "w-001");

    repo.write(
        "doc/work/w-001.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Первая работа, уточнена\"),\n    slice: crate::slice::s-001,\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    let planning = commit(&repo, "w-001", &["doc/work/w-001.rs"]);
    assert_eq!(guard_line(&planning), None, "{}", planning.output());

    repo.write("doc/journal.toml", "# журнал\n");
    let journal = commit(&repo, "w-001", &["doc/journal.toml"]);
    assert_eq!(guard_line(&journal), None, "{}", journal.output());
}

/// Машинный исход строки не несёт: схема не меняется.
#[test]
fn json_carries_no_guard_line() {
    let repo = planned_repo("inflight-guard-json");
    snapshot(&repo, "w-001");
    repo.write("feature.txt", "правка\n");

    let run = commit_json(
        &repo,
        "[FEAT](cli): правка\n\nDacc-Work: w-001\n",
        &["feature.txt"],
    );
    assert_eq!(run.code, 0, "{}", run.output());
    assert_eq!(guard_line(&run), None, "{}", run.output());
    assert!(
        run.verdict().contains("\"schema\":\"dacc-outcome\""),
        "{}",
        run.output()
    );
}
