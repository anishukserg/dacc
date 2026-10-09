use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-evidence-tree-hash",
    specification: crate::rfc::rfc_2026_002,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "привязать доказательство к коммиту или к дереву с журналом — событие несло бы то, чего нет в момент прогона"
        ),
        tests: nonempty![crate::anchor::tree_hash_evidence],
    }),
    statement: NonEmptyStr::new(
        "Доказательство привязано к хэшу дерева, а не коммита: коммита ещё нет в момент прогона."
    ),
    rationale: "Событие landed несёт хэш дерева без журнала (proof::content_hash), и прогоны гейтов идут на этом дереве до коммита: доказательство указывает на то, что проверялось. Обход опробован тестом tree-hash-evidence: хэш дерева не меняется от журнала и не зависит от коммита.",
    enforced_by: &[crate::anchor::tree_hash_proof],
    tests: &[crate::anchor::tree_hash_evidence],
);
