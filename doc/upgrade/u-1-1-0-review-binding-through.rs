use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-review-binding-through",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new(
        "dacc.toml takes a new key, review_binding_through = \"<commit hash>\": the recheck of landings in the journal (gate --journal-only, pre-push, CI) does not judge the binding of a review to the tree (review-stale, review-not-durable) for a landing written into the journal up to that commit; every other check of the landing stays and a new landing is never forgiven; the key counts only when the commit that introduced it is landed by a profile holding the loosen right; introducing it or moving it forward is a loosening (a Dacc-Loosen trailer, not a signature), moving it back or dropping it is free; the executor of a landing is declared in the journal, not attested, and only loosen_requires_signature with signed commits attests it; it is meant for a project whose journal holds landings made by review snapshots (see u-1-1-0-review-durable)"
    ),
    how: NonEmptyStr::new(
        "only if the recheck of your journal (pre-push, CI, gate --journal-only) names review-stale or review-not-durable for landings made before the upgrade; otherwise nothing to change. Set review_binding_through = \"<hash>\" in dacc.toml to the last commit before the upgrade (git rev-parse HEAD); commit it with the trailers Dacc-Work: <w-slug> and Dacc-Loosen: <reason>; the maintainer lands that work under a profile holding loosen: DACC_EXECUTOR=<maintainer> cargo dacc work done <w-slug> -m \"<subject>\" without paths. Until it is landed the recheck refuses as before and says why the boundary does not apply; after it, landings written up to the boundary pass, new ones are judged in full. The boundary names a commit before the commit that declares it. See adr-2026-080"
    );
    action: UpgradeAction::None,
);
