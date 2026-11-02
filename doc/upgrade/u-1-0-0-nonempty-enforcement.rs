use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-nonempty-enforcement",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("knowledge schema: Enforced::Adversarial.tests is NonEmpty<AnchorId>, an invariant with status Claimed must have non-empty tests, Guarantee fields are private and attack must differ from control, NonEmptyStr rejects strings made only of Unicode White_Space"),
    how: NonEmptyStr::new(
        "in doc/invariant records replace tests: &[a, b] with tests: nonempty![a, b] (add use dacc_core::nonempty;) inside Enforced::Adversarial { bypass, tests }; an empty list there no longer compiles; Invariant.tests keeps its &[..] form, but an invariant with status Claimed and tests: &[] is refused with E0080, so name at least one test anchor or use Planned; write doc/guarantee records only through dacc_knowledge::guarantee! with promise, attack, control in this order, and give attack and control different anchors (equal anchors fail with E0080); build Guarantee values with Guarantee::new and read them through the id(), promise(), attack(), control() accessors instead of public fields; a NonEmptyStr made only of Unicode white space (U+00A0, U+2003, U+3000 and the rest of White_Space) is now refused at compile time like an empty one, so give such fields real content; only the tests: inside Enforced::Adversarial { bypass, tests } changes to nonempty![...]; the tests: field of invariant! itself keeps &[...]; add nonempty to the existing `use dacc_core::{...}` of the record; a script that rewrites the first tests: after Enforced::Adversarial is enough"
    );
    action: UpgradeAction::Required,
);
