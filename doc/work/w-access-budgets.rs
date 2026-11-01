use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-access-budgets",
    title: NonEmptyStr::new("Потолки в байтах для читающих команд и свёртка повторов digest"),
    slice: crate::slice::s_access_budgets,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_073),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Ответы show, refs, find, brief, where, digest и run получают потолок в байтах для текста и для JSON: усечение структурное, с полями shown, total и truncated, JSON остаётся разбираемым, а ответ называет, как получить остальное; тест проверяет правдивость счётчиков на каждой команде. Digest сворачивает сообщения с тем же кодом и текстом в одно с числом и первым местом: на журналах AngaraBase с ошибками ответ был почти равен журналу, до 106 КБ, хотя на 583 ошибки различных пар кода и текста 79. Корневые причины и упавшие тесты идут раньше предупреждений и не вытесняются ими. В тексте пропущенные nextest названы skipped, а не ignored. Размер ответов до и после снят на всех журналах AngaraBase и назван в коммите; запись invariant! держит потолок анкерами кода и теста."),
);
