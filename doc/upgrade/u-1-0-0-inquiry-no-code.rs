use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-inquiry-no-code",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("a commit whose Dacc-Work trailers all name Inquiry works may change only the registry dir and Markdown"),
    how: NonEmptyStr::new(
        "an investigation adds no code: a commit whose Dacc-Work trailers all name Inquiry works and that changes any path outside the registry dir (doc in dacc.toml) or *.md files is refused with inquiry-lands-code, by the commit-msg hook and by msg-check --range; move the code change into a commit that names a non-Inquiry work. A range judges only commits whose Cargo.lock pins dacc-work 1.0.0 or newer, so earlier history is not judged retroactively; a tree without Cargo.lock or a dacc-work entry is judged, and a commit being created is always judged by the current tool"
    );
    action: UpgradeAction::Required,
);
