//! Граф записей слоя доступа знает заявки, компоненты и правила (работа
//! w-access-new-records): `refs` связывает заявку с работой, решением и
//! инвариантом, правило с решением-происхождением и компонентами, компонент с
//! членом рабочего пространства; `find` доходит до новых видов.
#![expect(
    clippy::let_underscore_untyped,
    reason = "LINT-DEBT: 1 место на 2026-12-15"
)]
#![expect(let_underscore_drop, reason = "LINT-DEBT: 1 место на 2026-12-15")]

use crate::common;

use common::records::{assert_has, json, registry, text};

/// Заявка ссылается на работу, решение, инвариант и профиль владельца; на неё
/// ссылается работа по происхождению Request; решение и инвариант видят
/// заявки, что ими отвечены.
#[test]
fn refs_connect_intakes_with_works_and_knowledge() {
    let repo = registry("access-new-refs-intake");
    assert_has(
        &text(&repo, &["refs", "i-became"]),
        &[
            "-> admission a-maintainer\n",
            "-> work w-001\n",
            "<- work w-001\n",
        ],
    );
    assert_has(
        &text(&repo, &["refs", "i-decided"]),
        &["-> adr adr-2026-001\n"],
    );
    assert_has(
        &text(&repo, &["refs", "i-answered"]),
        &["-> invariant i-answers\n"],
    );
    assert_has(
        &text(&repo, &["refs", "w-001"]),
        &["-> intake i-became\n", "<- intake i-became\n"],
    );
    assert_has(
        &text(&repo, &["refs", "i-answers"]),
        &["<- intake i-answered\n"],
    );
    assert_has(
        &text(&repo, &["refs", "adr-2026-001"]),
        &[
            "<- intake i-decided\n",
            "<- rule r-file-size\n",
            "<- rule r-no-env\n",
        ],
    );

    let refs = json(&repo, &["refs", "i-became"]);
    assert_eq!(refs.get("schema").text(), "dacc-refs");
    assert_eq!(refs.get("outgoing").column("id"), ["a-maintainer", "w-001"]);
    assert_eq!(refs.get("outgoing").column("kind"), ["admission", "work"]);
    assert_eq!(refs.get("incoming").column("id"), ["w-001"]);
    assert_eq!(refs.get("incoming").column("kind"), ["work"]);
}

/// Правило ссылается на решение-происхождение и на работу, гасящую долг;
/// компонент с входом `Macro` подчинён правилу, изъятый — нет.
#[test]
fn refs_connect_rules_with_their_origin_and_components() {
    let repo = registry("access-new-refs-rule");
    let out = text(&repo, &["refs", "r-no-env"]);
    assert_has(
        &out,
        &[
            "-> adr adr-2026-001\n",
            "-> work w-001\n",
            "<- component c-alpha-core (via rules entry)\n",
        ],
    );
    assert!(!out.contains("c-snake-pkg"), "{out}");

    let refs = json(&repo, &["refs", "r-no-env"]);
    assert_eq!(refs.get("outgoing").column("id"), ["adr-2026-001", "w-001"]);
    let incoming = refs.get("incoming").list();
    let component = incoming
        .iter()
        .find(|edge| edge.get("kind").text() == "component")
        .expect("компонент в входящих");
    assert_eq!(component.keys(), ["kind", "id", "via"]);
    assert_eq!(component.get("id").text(), "c-alpha-core");
    assert_eq!(component.get("via").text(), "rules-entry");
}

/// Компонент ссылается на члена и на правила, что его судят; изъятый
/// компонент называет только члена.
#[test]
fn refs_connect_components_with_members_and_rules() {
    let repo = registry("access-new-refs-component");
    assert_has(
        &text(&repo, &["refs", "c-alpha-core"]),
        &[
            "-> member alpha-core\n",
            "-> rule r-file-size (via rules entry)\n",
            "-> rule r-no-env (via rules entry)\n",
        ],
    );
    let exempt = text(&repo, &["refs", "c-snake-pkg"]);
    assert_has(&exempt, &["-> member snake_pkg\n"]);
    assert!(!exempt.contains("rule"), "{exempt}");

    let refs = json(&repo, &["refs", "c-alpha-core"]);
    assert_eq!(
        refs.get("outgoing").column("kind"),
        ["member", "rule", "rule"]
    );
    assert_eq!(
        refs.get("outgoing").column("id"),
        ["alpha-core", "r-file-size", "r-no-env"]
    );
}

/// Поиск доходит до новых видов и подписывает их так же, как перечень.
#[test]
fn find_reaches_the_new_kinds() {
    let repo = registry("access-new-find");
    assert_has(
        &text(&repo, &["find", "ForbiddenPattern"]),
        &["rule r-no-env — ForbiddenPattern pattern="],
    );
    assert_has(
        &text(&repo, &["find", "snake_pkg"]),
        &["component c-snake-pkg — snake_pkg (Access, Maintainers)\n"],
    );
    assert_has(
        &text(&repo, &["find", "Заявка открыта"]),
        &["intake i-open — Заявка открыта\n"],
    );
}

/// Директива агентов называет команды записей и их виды, новые среди них:
/// агент узнаёт о `ls intake` из AGENTS.md, а не из поиска по дереву.
#[test]
fn the_agent_directive_names_the_record_commands_and_the_new_kinds() {
    let repo = registry("access-new-agents");
    let _ = text(&repo, &["emit", "all"]);
    let agents = std::fs::read_to_string(repo.path("AGENTS.md")).expect("AGENTS.md записан");
    // Перенос строк директивы не важен: сравнивается текст по словам.
    let words = agents.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_has(
        &words,
        &[
            "`cargo dacc ls <kind> [--status <status>]`, `show <id>`, `refs <id>` and `find <text>`",
            "Kinds of `ls`: thrust, slice, work, obligation, limitation, upgrade, invariant, \
             review, guarantee, level, admission, adr, rfc, intake, component, third_party, rule.",
        ],
    );
    // Первая строка успеха называет, что свежо: `AGENTS.md` идёт первым.
    let check = text(&repo, &["emit", "all", "--check"]);
    let first = check.lines().next().unwrap_or_default();
    assert!(
        first.starts_with("emit all --check: fresh: AGENTS.md"),
        "{check}"
    );
}
