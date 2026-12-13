use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-agent-commands",
    title: NonEmptyStr::new("Четыре команды tools/agent по контракту портфеля: check, test, gate, commit"),
    slice: crate::slice::s_agent_harness,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("бриф владельца 2026-12-13 по решениям портфеля D-006 и D-007: обвязка агента вне кода продукта, без архитектурного следа; тонкие обёртки над cargo dacc run, gate и commit в tools/agent, крейты продукта не меняются") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("tools/agent/check [пути] гонит cargo fmt --check и cargo dacc run clippy --all-targets -- -D warnings по крейтам, которых касаются пути (без путей — изменения относительно HEAD и неотслеживаемые файлы), и укладывается в 60 с; test <фильтр> [опции] — cargo dacc run nextest; gate — cargo dacc gate рабочего дерева; commit [--work <w-slug>] -F <файл> -- <пути> — cargo dacc commit только названных путей, --work дописывает трейлер Dacc-Work, если его нет, а чужой трейлер — отказ. Первая строка — вердикт CHECK/TEST/GATE/COMMIT, последняя — LOG: <путь>, ответ не больше 8 КБ, код возврата 0 только при OK. Обёртки не добавляют проверок сверх тех, что уже делают cargo dacc и cargo."),
);
