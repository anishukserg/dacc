use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-floor-review-binding",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("the binding of a review to the reviewed tree no longer counts a raised exact doctest_floor as a divergence: when dacc.toml of the landing commit equals dacc.toml of the reviewed commit in every parsed value except doctest_floor, and the floor is higher, the review still binds (work done raises the floor itself when more attacks pass, after the reviewer read the commit); any other change of dacc.toml, a lowered or first-set floor and an unreadable file stay a divergence and are refused with review-stale"),
    how: NonEmptyStr::new(
        "nothing to change in a project; a work that adds attack doctests and lands through cargo dacc work done on a bound review no longer needs a second review for the floor raise, and a landing that changes dacc.toml in any other way still needs a review that names a commit with that change"
    );
    action: UpgradeAction::None,
);
