//! Сценарии команды slice close (решение 15): закрытие среза требует
//! исполняемого контракта спецификации и погашенных обязательств.
#![expect(clippy::doc_markdown, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::shadow_unrelated, reason = "LINT-DEBT: 2 места на 2026-12-15")]

mod common;
mod work_support;

use work_support::*;

/// Контракт спецификации имеет исполнителя (работа w-contract-close-gate):
/// закрытие среза требует записи инварианта своей спецификации со статусом
/// Enforced и живым якорем enforced_by.
#[test]
fn slice_close_demands_an_enforced_contract() {
    let repo = planned_repo("work-contract-close");
    minimal_crate(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "--allow-empty",
        "-q",
        "-m",
        "[CHORE](cli): минимальный крейт",
        "-m",
        "Dacc-Work: w-001",
    ]);
    assert_ok(&repo.tool(&["work", "drop", "w-001", "--reason", "снята"]));
    assert_ok(&repo.tool(&["work", "drop", "w-002", "--reason", "снята"]));

    // Спецификация без записи инварианта — контракт без исполнителя.
    std::fs::remove_file(repo.path("doc/invariant/i-001.rs")).unwrap();
    let refused = repo.tool(&["slice", "close", "s-001"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.verdict().contains("contract"),
        "{}",
        refused.output()
    );

    // Запись без Enforced — тоже отказ.
    repo.write(
        "doc/invariant/i-001.rs",
        "dacc_knowledge::invariant!(\"i-001\",\n    specification: crate::rfc::rfc_001,\n    status: InvariantStatus::Planned,\n    statement: NonEmptyStr::new(\"инвариант\"),\n    rationale: \"обоснование\",\n    enforced_by: &[],\n    tests: &[crate::anchor::plan_ir],\n);\n",
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): черновик инварианта",
        "-m",
        "Dacc-Work: w-001",
    ]);
    let refused = repo.tool(&["slice", "close", "s-001"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.verdict().contains("Enforced"),
        "{}",
        refused.output()
    );

    // Enforced с живым якорем закрывает срез.
    repo.write(
        "doc/invariant/i-001.rs",
        "dacc_knowledge::invariant!(\"i-001\",\n    specification: crate::rfc::rfc_001,\n    status: InvariantStatus::Enforced(Enforced::Unrepresentable),\n    statement: NonEmptyStr::new(\"инвариант держится\"),\n    rationale: \"обоснование\",\n    enforced_by: &[crate::anchor::plan_ir],\n    tests: &[crate::anchor::plan_ir],\n);\n",
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): инвариант исполнен",
        "-m",
        "Dacc-Work: w-001",
    ]);
    assert_ok(&repo.tool(&["slice", "close", "s-001"]));
}

/// Разбор значений, а не подстрок (работа w-record-parse): мультилайн,
/// комментарий и перенос строки не обходят проверку контракта.
#[test]
fn slice_close_reads_values_not_substrings() {
    let repo = planned_repo("work-record-parse");
    minimal_crate(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "--allow-empty",
        "-q",
        "-m",
        "[CHORE](cli): минимальный крейт",
        "-m",
        "Dacc-Work: w-001",
    ]);
    assert_ok(&repo.tool(&["work", "drop", "w-001", "--reason", "снята"]));
    assert_ok(&repo.tool(&["work", "drop", "w-002", "--reason", "снята"]));

    let commit_record = |text: &str, subject: &str| {
        repo.write("doc/invariant/i-001.rs", text);
        repo.git(&["add", "-A"]);
        repo.git(&["commit", "-q", "-m", subject, "-m", "Dacc-Work: w-001"]);
    };

    // Пустой якорь мультилайном — это пустой якорь, а не живой.
    commit_record(
        "dacc_knowledge::invariant!(\"i-001\",\n    specification: crate::rfc::rfc_001,\n    status: InvariantStatus::Enforced(Enforced::Unrepresentable),\n    statement: NonEmptyStr::new(\"инвариант\"),\n    rationale: \"обоснование\",\n    enforced_by: &[\n    ],\n    tests: &[crate::anchor::plan_ir],\n);\n",
        "[CHORE](cli): пустой якорь мультилайном",
    );
    let refused = repo.tool(&["slice", "close", "s-001"]);
    assert_eq!(refused.code, 1, "{}", refused.output());

    // Статус в комментарии и rationale — не статус записи.
    commit_record(
        "dacc_knowledge::invariant!(\"i-001\",\n    specification: crate::rfc::rfc_001,\n    // InvariantStatus::Enforced после рефакторинга\n    status: InvariantStatus::Planned,\n    statement: NonEmptyStr::new(\"инвариант\"),\n    rationale: \"планируется InvariantStatus::Enforced\",\n    enforced_by: &[crate::anchor::plan_ir],\n    tests: &[crate::anchor::plan_ir],\n);\n",
        "[CHORE](cli): статус в комментарии",
    );
    let refused = repo.tool(&["slice", "close", "s-001"]);
    assert_eq!(refused.code, 1, "{}", refused.output());

    // Перенос строки в пути читается верно: валидная запись закрывает срез.
    commit_record(
        "dacc_knowledge::invariant!(\"i-001\",\n    specification:\n        crate::rfc::rfc_001,\n    status: InvariantStatus::Enforced(Enforced::Unrepresentable),\n    statement: NonEmptyStr::new(\"инвариант\"),\n    rationale: \"обоснование\",\n    enforced_by: &[crate::anchor::plan_ir],\n    tests: &[crate::anchor::plan_ir],\n);\n",
        "[CHORE](cli): перенос пути",
    );
    assert_ok(&repo.tool(&["slice", "close", "s-001"]));
}

/// Enforced требует якоря на исполняемый тест (работа w-enforced-needs-tests):
/// статус без тестового якоря — заявление, а не доказательство.
#[test]
fn slice_close_demands_a_test_anchor_for_enforced() {
    let repo = planned_repo("work-test-anchor");
    minimal_crate(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "--allow-empty",
        "-q",
        "-m",
        "[CHORE](cli): минимальный крейт",
        "-m",
        "Dacc-Work: w-001",
    ]);
    assert_ok(&repo.tool(&["work", "drop", "w-001", "--reason", "снята"]));
    assert_ok(&repo.tool(&["work", "drop", "w-002", "--reason", "снята"]));

    let commit_record = |text: &str, subject: &str| {
        repo.write("doc/invariant/i-001.rs", text);
        repo.git(&["add", "-A"]);
        repo.git(&["commit", "-q", "-m", subject, "-m", "Dacc-Work: w-001"]);
    };

    // Enforced с живым якорем кода, но без тестового якоря — отказ.
    commit_record(
        "dacc_knowledge::invariant!(\"i-001\",\n    specification: crate::rfc::rfc_001,\n    status: InvariantStatus::Enforced(Enforced::Unrepresentable),\n    statement: NonEmptyStr::new(\"инвариант\"),\n    rationale: \"обоснование\",\n    enforced_by: &[crate::anchor::plan_ir],\n    tests: &[],\n);\n",
        "[CHORE](cli): без тестового якоря",
    );
    let refused = repo.tool(&["slice", "close", "s-001"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(
        refused.verdict().contains("test anchor"),
        "{}",
        refused.output()
    );

    // Тестовый якорь закрывает срез.
    commit_record(
        "dacc_knowledge::invariant!(\"i-001\",\n    specification: crate::rfc::rfc_001,\n    status: InvariantStatus::Enforced(Enforced::Unrepresentable),\n    statement: NonEmptyStr::new(\"инвариант\"),\n    rationale: \"обоснование\",\n    enforced_by: &[crate::anchor::plan_ir],\n    tests: &[crate::anchor::probe],\n);\n",
        "[CHORE](cli): тестовый якорь",
    );
    assert_ok(&repo.tool(&["slice", "close", "s-001"]));
}

/// slice close отказывает, пока обязательство работ среза не погашено
/// приземлённой работой WorkOrigin::Obligation (решение 35, работа
/// w-close-obligation): отказ называет обязательство кодом
/// obligation-not-redeemed, а погашение открывает закрытие.
#[test]
fn slice_close_refuses_an_unredeemed_obligation() {
    let repo = planned_repo("work-obligation-close");
    ignore_probe_build(&repo);
    repo.write(
        "doc/obligation/o-001.rs",
        "dacc_work::obligation!(\"o-001\",\n    title: NonEmptyStr::new(\"Погасить открытый вопрос\"),\n    discharge: Discharge::Obligation,\n    criteria: nonempty_str![\"названа мера решения\"],\n);\n",
    );
    repo.write(
        "doc/work/w-003.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Погашение обязательства\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Obligation(crate::obligation::o_001),\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    minimal_crate(&repo);
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "--allow-empty",
        "-q",
        "-m",
        "[CHORE](cli): обязательство и крейт",
        "-m",
        "Dacc-Work: w-001",
    ]);
    assert_ok(&repo.tool(&["work", "land", "w-001"]));
    assert_ok(&repo.tool(&["work", "drop", "w-002", "--reason", "замещена"]));
    assert_ok(&repo.tool(&["work", "drop", "w-003", "--reason", "вопрос отложен"]));

    // Обязательство не погашено: закрытие отказывает и называет его.
    let refused = repo.tool(&["slice", "close", "s-001"]);
    assert_eq!(refused.code, 1, "{}", refused.output());
    assert!(refused.verdict().contains("o-001"), "{}", refused.output());
    assert!(
        refused.verdict().contains("obligation-not-redeemed"),
        "{}",
        refused.output()
    );

    // Погашение — приземлённая работа с происхождением WorkOrigin::Obligation.
    repo.write(
        "doc/work/w-004.rs",
        "dacc_work::work!(1,\n    title: NonEmptyStr::new(\"Настоящее погашение\"),\n    slice: crate::slice::s-001,\n    origin: WorkOrigin::Obligation(crate::obligation::o_001),\n    taxon: taxon!(Subsystem, Cli),\n);\n",
    );
    repo.git(&["add", "-A"]);
    repo.git(&[
        "commit",
        "-q",
        "-m",
        "[CHORE](cli): работа погашения",
        "-m",
        "Dacc-Work: w-004",
    ]);
    assert_ok(&repo.tool(&["work", "land", "w-004"]));
    assert_ok(&repo.tool(&["slice", "close", "s-001"]));
}
