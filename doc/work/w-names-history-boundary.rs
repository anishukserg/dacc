use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-names-history-boundary",
    title: NonEmptyStr::new("Граница истории: pre-push судит имена только в коммитах после границы"),
    slice: crate::slice::s_1_1_0_names_history,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_081),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("pre-push судит внешние имена только в коммитах после границы истории; граница — приземление w-names-guard (9cdd8fb), её хеш записан в перечне doc/names-boundary.txt; старые коммиты сохраняют имена (решение 81, ответ штаба 2026-12-13); push новой ветки судит только коммиты после границы, подложенное имя в новом коммите — отказ. Формат границы: строка `@history-boundary <полный sha>` в перечне — не путь исключения и судится на имена, как комментарий; pre-push читает её из перечня отправляемой вершины, граница вне репозитория, не предок вершины или записанная неверно (не полный sha, несколько строк) — отказ, нет директивы — судится вся история; сдвиг границы вперёд — ослабление, его держит ревью. Плюс строка в tools/agent/card-reviewer.md: правка любого из 17 файлов перечня — проверить, что новых имён нет, а граница истории не сдвинута."),
);
