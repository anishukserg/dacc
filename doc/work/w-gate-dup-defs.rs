use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-dup-defs",
    title: NonEmptyStr::new("Близкие копии: шаг калитки на find-dup-defs 0.19.7 с адаптером и базой"),
    slice: crate::slice::s_1_2_0_dup_defs,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_082),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Шаг калитки dup_defs на ярусе коммита: команда шага в dacc.toml запускает find-dup-defs 0.19.7 с --only rs --json и порогом --error-thickness; порог и каталоги задаёт проект в своей настройке (у дерева dacc — 0.3 и каталоги членов), правка команды шага — ручка ослабления. Встроенный адаптер find-dup-defs принимает код 1 инструмента (есть ERROR) как отчёт, иной ненулевой код — отказ; берёт членов кластеров уровня ERROR; строка базы — на члена: ключ — вид, имя и файл (номер по порядку, если в файле несколько одноимённых), описание — прочие файлы кластера; отчёт без групп, без summary или с битым JSON — отказ шага. База tools/baseline/dup-defs.txt — то, что даёт адаптер на дереве работы; число и состав — в сдаче. Прочие кластеры — в ночной отчёт: шаг dup_defs_report яруса nightly без базы. Файл, который инструмент не разобрал, и каталог, которого нет, при других каталогах команды не судятся — ограничение Accepted с названной границей: синтаксическую ошибку ловят шаги сборки."),
);
