use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-quality-files",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 any edit of a quality-rules file is a loosening of the ratchet: without a Dacc-Loosen trailer the commit-msg hook and the gate refuse it as loosening-unstated and name the knob, and a work that lands it needs a profile with the loosen right (loosen-denied otherwise). Tightening cannot be told from loosening by text, so every edit counts. Protected files: clippy.toml, .clippy.toml, deny.toml and rustqual.toml in any directory, .cargo/config.toml and the old name .cargo/config under any directory, every file named by the new dacc.toml key quality_files (it adds to that list; an element without a `/` is a file name in any directory, an element with a `/` is a path from the root: the path itself and everything under it, so a directory protects its files; an absolute element, one with a `.` or `..` component and an empty one are refused as a settings error), and the lint tables of every Cargo.toml ([lints], [lints.*], [workspace.lints], [workspace.lints.*] and dotted keys lints.* or workspace.lints.*), compared by their code lines. A file listed in the new key quality_baselines may only shrink. Knobs: `quality file changed: <path>`, `lints table changed: <path>`, `lints table missing: <path>` (a new package manifest, absent in the parent and with a [package] table in its code, that has no lint table; a renamed manifest counts by the new path), `quality baseline grew: <path>`, `quality_files narrowed: <element>` and `quality_baselines narrowed: <element>`. Free: an edit that touches only comments or blank lines of a Cargo.toml, [workspace.dependencies] and every other part of a manifest, a baseline edit that only deletes or reorders lines, adding an element to or introducing either key. A merge that edits a protected file when it resolves a conflict is judged like any commit (work w-rules-protection)"
    ),
    how: NonEmptyStr::new(
        "nothing to change to keep a tree that does not edit these files. A commit that edits one carries a Dacc-Loosen: <reason> trailer, and the work lands from a profile that holds the loosen right. To protect more files set quality_files in dacc.toml, for example quality_files = \"tools/nightly/coverage .config/nextest.toml\"; to keep a file of accepted violations that may only shrink set quality_baselines = \"<path>\". A dacc.toml that carries these keys is not read by a tool older than 1.2.0 (unknown key), so upgrade the tool before adding them"
    );
    action: UpgradeAction::Required,
);
