use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-2-0-names-identifiers",
    from: NonEmptyStr::new("1.1.0"),
    to: NonEmptyStr::new("1.2.0"),
    subject: NonEmptyStr::new(
        "from 1.2.0 the boundary list doc/names-boundary.txt no longer frees a listed file as a whole: the external-names step of the gate and push-check free only the identifiers of the listed paths. An identifier is the file name of a listed path without its extension, if it holds a `-` or a `_`, in the kebab and the snake form (a directory is not one; a name without a separator, as `journal`, is not one). A name in a listed file is free only if it stands whole inside an occurrence of an identifier that is not glued to a letter, a digit, a `-` or a `_`; every other occurrence of a name, one that crosses the edge of an identifier or stands in a longer slug included, is refused like in any other file (`external name in file: <path>`; push-check names the file and the commit). The list itself is judged as before: its comments and directives, not its path lines. The verdict cache of push-check keys a listed file by the set of identifiers of the list of its own commit"
    ),
    how: NonEmptyStr::new(
        "nothing to change if every listed file holds a name only inside identifiers of the listed paths. Otherwise the gate refuses the file: rewrite the text so that the name stands only in such an identifier, as the registry of a listed work cites its slug, or take the file off the list; the list is a protected file (quality_files), so an edit of it takes a Dacc-Loosen trailer, and its header may still say that its files are not judged: update it there. A project without doc/names-boundary.txt or without the list of external names is not affected. Pushed history needs no rewriting: push-check judges commits after the history boundary only, and a verdict of an earlier tool version is not counted by 1.2.0. An unpushed commit made before the upgrade is judged by the new rule; a leak in it is fixed only by rewriting the unpushed commits (as in u-1-2-0-quality-files)"
    );
    action: UpgradeAction::Required,
);
