use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-api-lints",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "three names of the public Rust API changed so that the clippy lints of the standard hold on it: the variant dacc_journal::Proof::MutationProof is now Proof::Mutation (the journal, the key mutation_proof, the flag --mutation-proof and the output of every command are unchanged, and journals written before the change are read as before), the variants of dacc_work::Discharge lose the prefix By (Discharge::ByObligation is Discharge::Obligation, Discharge::ByDecision(adr) is Discharge::Decision(adr), Discharge::BySpecification(rfc) is Discharge::Specification(rfc)), and dacc_scan::check_inline_links is generic over the hasher of the set: check_inline_links<S: BuildHasher>(text, file, anchors: &HashSet<&str, S>)"
    ),
    how: NonEmptyStr::new(
        "(1) in obligation! records and in Rust code that builds or matches dacc_work::Discharge: ByObligation -> Obligation, ByDecision( -> Decision(, BySpecification( -> Specification( (a project that followed the 0.6.0 step naming the old spellings applies this after it). (2) dacc_journal::Proof::MutationProof -> Proof::Mutation in Rust code; the journal, the key mutation_proof and the flag --mutation-proof are unchanged. (3) dacc_scan::check_inline_links is generic over S: BuildHasher: a call with a std HashSet compiles as before, but a set built in the call (&v.iter().copied().collect()) now needs its type named (HashSet<&str>), else E0283; code that names the signature (fn pointer, wrapper) takes the same S"
    );
    action: UpgradeAction::Required,
);
