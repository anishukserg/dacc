use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-digest-torn-line",
    title: NonEmptyStr::new("stderr в хвосте строки JSON cargo — digest теряет ошибку линковки"),
    slice: crate::slice::s_1_2_0_digest_torn_line,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_004, violated: NonEmptyStr::new("digest называет корневые причины и путь к полному логу") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Строка журнала, где за значением JSON cargo без перевода строки идёт текст stderr (nextest пишет строку и её перевод строки двумя записями, stderr cargo ложится между ними), читается как сообщение cargo, а хвост судится отдельной строкой теми же проверками (заголовок ошибки в хвосте — ошибка, хвост `{\"reason\":` — сообщение cargo): digest называет ошибку и её причину — у ошибки линковки без спана раздел «errors without a span», — а не «unreadable cargo JSON line». Отказ разбора строки называет свой класс по тексту отказа читателя, без текста строки: обрыв посреди значения (cut inside a value), не JSON (not valid JSON), вложенность глубже предела (nested deeper than 1024 levels). Тест, красный до правки: журнал из пяти строк, как у упавшего gate_diag::a_linker_error_keeps_the_note_that_names_the_missing_library. Случай, когда stderr ложится перед `{`, записан ограничением с границей. Запись upgrade 1.2.0 о тексте отказа разбора"),
);
