use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-0-0-json-outcome",
    from: NonEmptyStr::new("0.6.0"),
    to: NonEmptyStr::new("1.0.0"),
    subject: NonEmptyStr::new("with --format json the last stdout line of commit, msg-check, gate, work, slice, journal, emit, hooks, hook, metrics and upgrade is one dacc-outcome object; four JSON answers changed shape"),
    how: NonEmptyStr::new(
        "read the LAST stdout line as {schema: dacc-outcome, command, ok, verdict: OK|REFUSED|FAIL, code, reason, fix, next, changed, data}. Changed shape: commit {ok, sha} and its refusal {ok, code, reason, exit_code} are now the outcome, the sha is data.sha and the paths are changed; msg-check {ok, checked, refused} is the outcome with data.checked and data.refused, the code and reason are those of the first problem; work next printed {schema: dacc-next, ...}, now data.admitted holds that same object; work state printed {works, closed_slices}, now data.state holds it. Added lines: after a refusal of work, slice and emit the old dacc-error line is still printed and the dacc-outcome line follows it; gate keeps its {ok, ...} line and the outcome follows it. Access commands (map, where, ls, show, refs, find, brief, state, status, board, drift, conformance, survey, help) keep their own answers; their dacc-error refusals gain the fields fix and next. help --format json lists every command and adds purpose and answer to each entry, and its cost field is now a class: instant, registry, commit or gate"
    );
    action: UpgradeAction::None,
);
