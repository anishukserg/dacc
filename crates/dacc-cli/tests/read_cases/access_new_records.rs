//! Слой доступа знает заявки, компоненты и правила (работа
//! w-access-new-records): `ls` и `show` отвечают по записям `intake!`,
//! `component!` и `rule!` текстом и машинным форматом, а агент не ищет их
//! поиском по тексту. Схемы ответов прежние: dacc-ls и dacc-show; у новых
//! видов `show` добавляет поле `fields`.
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 4 места на 2026-12-15")]

use crate::common;

use common::json::Json;
use common::records::{assert_has, json, registry, text};

/// Перечень заявок называет исход каждой; фильтр `--status` отбирает по нему
/// без учёта регистра, как у остальных видов.
#[test]
fn ls_lists_intakes_with_their_outcomes() {
    let repo = registry("access-new-ls-intake");
    assert_has(
        &text(&repo, &["ls", "intake"]),
        &[
            "i-answered  Answered  Заявка отвечена\n",
            "i-became  BecameWork  Заявка стала работой\n",
            "i-decided  DecidedBy  Заявка решена\n",
            "i-noted  Noted  Заявка принята к сведению\n",
            "i-open  Open  Заявка открыта\n",
        ],
    );
    let all = json(&repo, &["ls", "intake"]);
    assert_eq!(all.get("schema").text(), "dacc-ls");
    assert_eq!(all.get("kind").text(), "intake");
    assert_eq!(
        all.get("records").column("id"),
        ["i-answered", "i-became", "i-decided", "i-noted", "i-open"]
    );
    assert_eq!(
        all.get("records").column("status"),
        ["Answered", "BecameWork", "DecidedBy", "Noted", "Open"]
    );
    assert_eq!(all.get("total"), &Json::Number("5".to_owned()));
    assert_eq!(all.get("truncated"), &Json::Bool(false));

    let open = json(&repo, &["ls", "intake", "--status", "open"]);
    assert_eq!(open.get("records").column("id"), ["i-open"]);
    let none = text(&repo, &["ls", "intake", "--status", "Rejected"]);
    assert_eq!(none, "no records of kind intake\n");
}

/// Перечень компонентов: член со срезом подсистемы и владельца в строке,
/// статус — вход в правила.
#[test]
fn ls_lists_components_by_their_rules_entry() {
    let repo = registry("access-new-ls-component");
    assert_has(
        &text(&repo, &["ls", "component"]),
        &[
            "c-alpha-core  macro  alpha-core (Cli, Core)\n",
            "c-snake-pkg  exempt  snake_pkg (Access, Maintainers)\n",
        ],
    );
    let exempt = json(&repo, &["ls", "component", "--status", "exempt"]);
    assert_eq!(exempt.get("kind").text(), "component");
    assert_eq!(exempt.get("records").column("id"), ["c-snake-pkg"]);
}

/// Перечень правил: в строке мера с параметрами, статус — есть ли известный
/// долг.
#[test]
fn ls_lists_rules_with_their_measures_and_debt() {
    let repo = registry("access-new-ls-rule");
    assert_has(
        &text(&repo, &["ls", "rule"]),
        &[
            "r-file-size  clean  FileLines limit=500 test_limit=400\n",
            "r-no-env  debt  ForbiddenPattern pattern=\"std::env::var\" scope=[\"src/**\", \"!src/settings/**\"] production_only=true\n",
        ],
    );
    let debt = json(&repo, &["ls", "rule", "--status", "debt"]);
    assert_eq!(debt.get("records").column("id"), ["r-no-env"]);
    let record = &debt.get("records").list()[0];
    assert_eq!(record.keys(), ["id", "status", "title"]);
}

/// Неизвестный вид — отказ, который называет допустимые виды, и новые среди
/// них.
#[test]
fn ls_refuses_an_unknown_kind_and_names_the_new_ones() {
    let repo = registry("access-new-ls-unknown");
    let run = repo.tool(&["ls", "bogus"]);
    assert_ne!(run.code, 0, "{}", run.output());
    assert_has(
        &run.output(),
        &["kind-unknown", "intake", "component", "rule"],
    );
}

/// Заявка: вид, источник, владелец, даты и исход — поля, а не подстроки
/// комментариев.
#[test]
fn show_prints_the_fields_of_an_intake() {
    let repo = registry("access-new-show-intake");
    let out = text(&repo, &["show", "i-became"]);
    assert_has(
        &out,
        &[
            "intake i-became [BecameWork] Заявка стала работой\n",
            "kind: Request\n",
            "source: Пилот, 2026-10-18\n",
            "owner: a-maintainer\n",
            "opened: 2026-10-18\n",
            "due: 2026-11-15\n",
            "outcome: BecameWork\n",
            "outcome_ref: w-001\n",
            "dacc_work::intake!(\"i-became\"",
        ],
    );
    assert!(!out.contains("outcome_reason"), "{out}");

    let shown = json(&repo, &["show", "i-became"]);
    assert_eq!(shown.get("schema").text(), "dacc-show");
    assert_eq!(shown.get("kind").text(), "intake");
    assert_eq!(shown.get("status").text(), "BecameWork");
    assert!(shown.get("text").text().contains("dacc_work::intake!"));
    let fields = shown.get("fields");
    assert_eq!(
        fields.keys(),
        [
            "kind",
            "source",
            "owner",
            "opened",
            "due",
            "outcome",
            "outcome_ref",
            "outcome_reason"
        ]
    );
    assert_eq!(fields.get("due").text(), "2026-11-15");
    assert_eq!(fields.get("outcome").text(), "BecameWork");
    assert_eq!(fields.get("outcome_ref").text(), "w-001");
    assert_eq!(fields.get("outcome_reason"), &Json::Null);

    let noted = json(&repo, &["show", "i-noted"]);
    let fields = noted.get("fields");
    assert_eq!(fields.get("kind").text(), "Observation");
    assert_eq!(fields.get("outcome").text(), "Noted");
    assert_eq!(fields.get("outcome_reason").text(), "Принято к сведению");
    assert_eq!(fields.get("outcome_ref"), &Json::Null);

    let answered = json(&repo, &["show", "i-answered"]);
    let fields = answered.get("fields");
    assert_eq!(fields.get("outcome").text(), "Answered");
    assert_eq!(fields.get("outcome_ref").text(), "i-answers");
}

/// Компонент: член (имя пакета из снимка, не слаг), подсистема, владелец и
/// вход в правила с причиной изъятия.
#[test]
fn show_prints_the_fields_of_a_component() {
    let repo = registry("access-new-show-component");
    assert_has(
        &text(&repo, &["show", "c-alpha-core"]),
        &[
            "component c-alpha-core [macro] alpha-core (Cli, Core)\n",
            "member: alpha-core\n",
            "subsystem: Cli\n",
            "owner: Core\n",
            "rules: macro\n",
        ],
    );
    let alpha = json(&repo, &["show", "c-alpha-core"]);
    assert_eq!(alpha.get("kind").text(), "component");
    let fields = alpha.get("fields");
    assert_eq!(fields.keys(), ["member", "subsystem", "owner", "rules"]);
    assert_eq!(fields.get("rules").text(), "macro");

    // Имя пакета с подчёркиванием берётся из снимка, а не из слага.
    let snake = json(&repo, &["show", "c-snake-pkg"]);
    let fields = snake.get("fields");
    assert_eq!(fields.get("member").text(), "snake_pkg");
    assert_eq!(fields.get("subsystem").text(), "Access");
    assert_eq!(fields.get("owner").text(), "Maintainers");
    assert_eq!(fields.get("rules").text(), "exempt (не подключён)");
}

/// Запись сторонней зависимости (ADR-2026-082): `ls third_party` перечисляет её,
/// `show` называет поля — пакет, три оценки (имя варианта `Rating`, путь перед типом допустим) и
/// обоснование, `find` находит по пакету; поля читает общий разбор записей, комментарий с другим
/// пакетом поле не подменяет, а значение не той формы называется `unreadable`.
#[test]
fn the_readers_know_the_third_party_kind() {
    let repo = registry("access-new-third-party");
    repo.write(
        "doc/third_party/tp-chrono.rs",
        "// package: NonEmptyStr::new(\"fake\")\nuse dacc_core::NonEmptyStr;\n\n\
         dacc_work::third_party!(\"tp-chrono\",\n    title: NonEmptyStr::new(\"Даты и время\"),\n    \
         package: NonEmptyStr::new(\"chrono\"),\n    in_product: Rating::Yes,\n    \
         attack_surface: dacc_work::Rating::Indirect,\n    security_function: SOMETHING,\n    \
         rationale: NonEmptyStr::new(\"Разбор дат\"),\n);\n",
    );
    assert_has(
        &text(&repo, &["ls", "third_party"]),
        &["tp-chrono  -  Даты и время\n"],
    );
    assert_has(
        &text(&repo, &["show", "tp-chrono"]),
        &[
            "third_party tp-chrono [-] Даты и время\n",
            "package: chrono\n",
            "in_product: Yes\n",
            "attack_surface: Indirect\n",
            "rationale: Разбор дат\n",
        ],
    );
    let shown = json(&repo, &["show", "tp-chrono"]);
    assert_eq!(shown.get("kind").text(), "third_party");
    let fields = shown.get("fields");
    assert_eq!(fields.get("package").text(), "chrono");
    assert_eq!(fields.get("in_product").text(), "Yes");
    assert_eq!(fields.get("attack_surface").text(), "Indirect");
    assert_eq!(fields.get("rationale").text(), "Разбор дат");
    assert_eq!(fields.get("security_function").text(), "unreadable");
    assert_has(&text(&repo, &["find", "chrono"]), &["tp-chrono"]);
    assert_has(&text(&repo, &["refs", "tp-chrono"]), &["tp-chrono"]);
}

/// Оценка, записанная голым `Yes` после `use dacc::Rating::*`, собирается, но команда её не
/// читает: `show` называет её `unreadable` в тексте и в JSON, не опускает строку и не отказывает.
#[test]
fn a_third_party_rating_written_bare_is_shown_as_unreadable() {
    let repo = registry("access-new-third-party-bare");
    repo.write(
        "doc/third_party/tp-quote.rs",
        "use dacc_core::NonEmptyStr;\nuse dacc_work::Rating::*;\n\n\
         dacc_work::third_party!(\"tp-quote\",\n    title: NonEmptyStr::new(\"Токены\"),\n    \
         package: NonEmptyStr::new(\"quote\"),\n    in_product: Rating::Yes,\n    \
         attack_surface: Yes,\n    security_function: Rating::No,\n    \
         rationale: NonEmptyStr::new(\"Токены узлов\"),\n);\n",
    );
    assert_has(
        &text(&repo, &["show", "tp-quote"]),
        &[
            "in_product: Yes\n",
            "attack_surface: unreadable\n",
            "security_function: No\n",
        ],
    );
    let shown = json(&repo, &["show", "tp-quote"]);
    let fields = shown.get("fields");
    assert_eq!(fields.get("attack_surface").text(), "unreadable");
    assert_eq!(fields.get("security_function").text(), "No");
}

/// Правило: происхождение, мера с параметрами и известный долг по файлам.
#[test]
fn show_prints_the_fields_of_a_rule() {
    let repo = registry("access-new-show-rule");
    let out = text(&repo, &["show", "r-no-env"]);
    assert_has(
        &out,
        &[
            "rule r-no-env [debt] ForbiddenPattern pattern=",
            "origin: adr-2026-001\n",
            "measure: ForbiddenPattern\n",
            "params: pattern=\"std::env::var\" scope=[\"src/**\", \"!src/settings/**\"] production_only=true\n",
            "known:\n  - path=\"crates/alpha-core/src/a.rs\" measure=3 discharge=\"ByWork\" ref=\"w-001\"\n",
        ],
    );
    assert_has(
        &text(&repo, &["show", "r-file-size"]),
        &[
            "origin: adr-2026-001\n",
            "params: limit=500 test_limit=400\n",
            "known: none\n",
        ],
    );

    let shown = json(&repo, &["show", "r-no-env"]);
    assert_eq!(shown.get("kind").text(), "rule");
    assert_eq!(shown.get("status").text(), "debt");
    let fields = shown.get("fields");
    assert_eq!(fields.keys(), ["origin", "measure", "params", "known"]);
    assert_eq!(fields.get("origin").text(), "adr-2026-001");
    assert_eq!(fields.get("measure").text(), "ForbiddenPattern");
    let params = fields.get("params");
    assert_eq!(params.keys(), ["pattern", "scope", "production_only"]);
    assert_eq!(params.get("pattern").text(), "std::env::var");
    assert_eq!(
        params.get("scope"),
        &Json::List(vec![
            Json::Text("src/**".to_owned()),
            Json::Text("!src/settings/**".to_owned())
        ])
    );
    assert_eq!(params.get("production_only"), &Json::Bool(true));
    let debt = &fields.get("known").list()[0];
    assert_eq!(debt.keys(), ["path", "measure", "discharge", "ref"]);
    assert_eq!(debt.get("path").text(), "crates/alpha-core/src/a.rs");
    assert_eq!(debt.get("measure"), &Json::Number("3".to_owned()));
    assert_eq!(debt.get("discharge").text(), "ByWork");
    assert_eq!(debt.get("ref").text(), "w-001");

    let plain = json(&repo, &["show", "r-file-size"]);
    let fields = plain.get("fields");
    assert_eq!(
        fields.get("params").get("limit"),
        &Json::Number("500".to_owned())
    );
    assert_eq!(fields.get("known"), &Json::List(Vec::new()));
}

/// Виды, что были, отвечают прежней формой: поля `fields` у них нет; к ней
/// добавлены лишь поля усечения `shown`, `total` и `truncated` (работа
/// w-access-budgets).
#[test]
fn show_of_an_older_kind_keeps_its_shape() {
    let repo = registry("access-new-show-old");
    let shown = json(&repo, &["show", "adr-2026-001"]);
    assert_eq!(
        shown.keys(),
        [
            "schema",
            "kind",
            "id",
            "status",
            "title",
            "text",
            "shown",
            "total",
            "truncated"
        ]
    );
    assert!(!shown.get("truncated").flag());
    assert_eq!(shown.get("status").text(), "Active");
}
