use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-digest-torn-line",
    title: NonEmptyStr::new("Два круга по 0b3087c и c02c806 (правка 4c4b671): digest читает строку cargo с хвостом stderr; двойной счёт сообщения после заголовка без спана, счёт suppressed на разорванной строке и текст отказа `\\u` закрыты; находки закрыты"),
    angle: NonEmptyStr::new("Круг 1 по 0b3087c (родитель 97c3401): НЕ ГОДНО, одна P2 и четыре P3 (review-digest-torn-line). Круг 2 по c02c806 (родитель 4e6dd10): ГОДНО С ЗАМЕЧАНИЯМИ, две P3 (review-digest-torn-line-r2). Сверено: журналы воспроизведения; весь workspace на тестовой машине — 3270 и 3272 теста; мутации 1–12; дирижёр сам прогнал digest на журналах P2 и случаях (а) и (в): счёт по правилу."),
    work: crate::work::w_digest_torn_line,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("4c4b6716404a8f2dcab1e4806f047c23262f9848")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1 P2-1. crates/dacc-cli/src/access/digest_parse/scan.rs:159-161 и 225-235: сообщение cargo с хвостом stderr, стоящее сразу за текстовым заголовком без спана, считается дважды (`error[-] boom (×2)`, «2 errors» при одной ошибке): хвост получает общий номер строки, `span_after_heading` уменьшает его, и общий цикл судит всю строку заново."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта c02c806: хвост судится со своим номером строки, повтор — над хвостом, а не над всей строкой; тест a_torn_message_after_a_heading_without_a_span_is_counted_once; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-1. scan.rs:146: мутация `is_cargo_shaped(split.rest)` → `is_cargo_shaped(line)` выживает, ни один тест не различает отвергнутый хвост не в форме cargo (`{msg}{broken`) и текст."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта c02c806: тест `{msg}{broken` — одна ошибка, отказа нет; мутация убита; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-2. crates/dacc-cli/src/json_read.rs:275-277: `\\u` с коротким остатком входа помечается как обрыв, хотя вход не кончился (`{\"reason\":\"\\u0\"}`), и сдвигает байт отказа для прочих пользователей `parse`."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта c02c806: обрыв — только если весь остаток шестнадцатеричные цифры, иначе отказ на месте escape с классом not valid JSON; текст отказа доведён в 4c4b671; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-3. doc/work/w-digest-torn-line.rs:11: исход работы называет класс «лишний текст после значения», которого в реализации больше нет."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта c02c806: исход называет классы cut inside a value, not valid JSON, nested deeper; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-4. doc/limitation/l-digest-stderr-before-brace.rs:7: ограничение называет только дорогое лечение («читать нечем»), хотя дешёвое есть — искать `{\"reason\":` после текстового префикса."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта c02c806: ограничение называет дешёвое лечение и причину отказа от него — JSON cargo в выводе тестов; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N1. Тест `merged` в crates/dacc-cli/src/access/digest_json_torn_tests.rs:94-98 закрепляет `suppressed == 1` по неверной причине: два просчёта гасят друг друга (откат счёта в scan.rs:171 теряет `+1` за предупреждение, а `error: could not compile` из хвоста добавляет своё в `settle`); счёт suppressed на разорванной строке неверен."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4c4b671: строка показана, если показана любая её часть (`tail_cascade`, `fold_entry`); тест a_line_shown_by_its_message_is_not_counted_as_suppressed; мутации 9–11 убиты; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N2. crates/dacc-cli/src/json_read.rs:281: для `{\"reason\":\"\\u0\"}` класс и байт верны, но текст отказа остаётся «a \\u escape is cut short», хотя вход не кончился."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4c4b671: при не-цифрах текст отказа — «needs four hex digits»; мутация 12 убита; сверено дирижёром.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 22),
);
