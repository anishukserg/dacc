use dacc_core::NonEmptyStr;
use dacc_work::UpgradeAction;

dacc_work::upgrade!("u-1-1-0-pattern-string-literal",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("a pattern of ForbiddenPattern, MarkerNear and PatternInventory takes a string in quotes as an atom that matches the value of a string literal: exact, \"text\"* by its start, i\"text\" without regard to ASCII case"),
    how: NonEmptyStr::new(
        "to match the value of a string literal write the string in quotes as one element of a pattern of ForbiddenPattern, MarkerNear or PatternInventory: \"text\" is the exact value, \"text\"* a value that starts with the text (the star right after the closing quote), i\"text\" ignores ASCII case, i\"text\"* both; r\"text\" is the same atom. A space changes the meaning (\"a\" * is an atom and the sign *). The value is the expanded one, as the compiler sees it. In a rule! record write the quotes in a raw string: pattern: r#\"( \"ANGARABASE_\"* | , \"ANGARABASE_\"*\"# finds a call argument that starts with ANGARABASE_. There is no search inside a string and no form \"contains\". Refused with the reason named: byte and C strings, characters and numbers, another identifier before a quote, a wrong escape, the empty prefix \"\"* , i\"\" and a repeated alternative. adr-2026-070"
    );
    action: UpgradeAction::None,
);
