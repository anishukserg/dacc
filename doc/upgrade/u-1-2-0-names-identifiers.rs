use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-names-identifiers",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 the boundary list doc/names-boundary.txt no longer frees a listed file as a whole: the external-names step of the gate and push-check free only the identifiers of the listed paths. An identifier is a component of a listed path (a directory or the file name without its extension) that holds a `-` or a `_`, in the kebab and the snake form; a word without a separator (`doc`, `journal`) is not one. The occurrences of the identifiers are cut from the text of a listed file and the names are searched in the rest, so a listed file that holds a name outside an identifier is refused like any other file (`external name in file: <path>`; push-check names the file and the commit). The list itself is judged as before: its comments and directives, not its path lines. The verdict cache of push-check keys a listed file by the set of identifiers of the list of its own commit"
    ),
    how: NonEmptyStr::new(
        "nothing to change if every listed file holds a name only inside the identifiers of the listed paths. Otherwise the gate refuses the file: rewrite the text so that the name stands only in an identifier of a listed path, as the registry of a listed work cites its slug, or take the file off the list; the list is a protected file (quality_files), so an edit of it takes a Dacc-Loosen trailer. The header of the list may still say that its files are not judged: update it in the same loosening commit. A project without doc/names-boundary.txt or without the list of external names is not affected. Pushed history needs no rewriting: push-check judges commits after the history boundary only, and a verdict of an earlier tool version is not counted by 1.2.0"
    );
    action: UpgradeAction::Required,
);
