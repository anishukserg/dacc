//! Связи проверок (решение 66, работа w-review-links): таблица
//! `REVIEW_LINKS` — по строке на запись `review!`.

use std::fmt::Write as _;

use crate::ScannedSlug;
use dacc_core::anchor_rules::slug_ident;

/// Таблица связей проверок: работа, проверяющий и признак открытых находок.
/// Порождается всегда, пустая при отсутствии записей: потребитель приземления
/// не различает реестр без проверок и реестр без каталога. Ссылки `work` и
/// `reviewer` — пути к порождённым константам, а не строки, поэтому проверка
/// несуществующей работы или неизвестным профилем не собирается.
pub(crate) fn emit_review_links(reviews: &[ScannedSlug]) -> String {
    let mut out = String::from(
        "/// The review links of the registry: the work reviewed, the reviewer profile and whether a finding is still open — one row per review record.\npub static REVIEW_LINKS: &[dacc_knowledge::ReviewLink] = &[\n",
    );
    for review in reviews {
        let _ = writeln!(
            out,
            "    dacc_knowledge::ReviewLink::of(&{}::REVIEW),",
            slug_ident(&review.slug)
        );
    }
    out.push_str("];\n\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Status;

    #[test]
    fn a_row_is_emitted_per_review_and_none_without() {
        let entry = ScannedSlug {
            slug: "v-one".into(),
            status: Status::Draft,
            file: "/x/v-one.rs".into(),
        };
        let code = emit_review_links(&[entry]);
        crate::tests::assert_no_swallowed_checks("review links", &code);
        assert!(
            code.contains("dacc_knowledge::ReviewLink::of(&v_one::REVIEW),"),
            "{code}"
        );
        assert!(!emit_review_links(&[]).contains("ReviewLink::of"));
    }
}
