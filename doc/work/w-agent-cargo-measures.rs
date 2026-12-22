use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-agent-cargo-measures",
    title: NonEmptyStr::new("Меры раннера для вердикта в анализаторе журналов"),
    slice: crate::slice::s_agent_measure,
    origin: WorkOrigin::Specification(crate::rfc::rfc_2026_004),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Анализатор журналов tools/agent-usage/turn_measures.py получает новую секцию `runner` только добавлением — меры, по которым w-agent-verdict выносит вердикт: доля запусков через раннер `cargo dacc run` по глаголам test, nextest, check и clippy (раннер распознаётся без `--hint`; fmt и прочие подкоманды в долю не входят); доля тех же запусков в цепочке и с выводом в файл вручную; разовые скрипты, называющие тест или калитку, и повторы той же команды cargo в одной сессии — на сто запусков; повтор — тот же текст команды второй и следующий раз в одной сессии. Разбор секция берёт у секции cargo вызовом, а не копией. Прежние секции, включая cargo, на архивной копии журналов базовой линии дают те же байты, analyze.py не меняется; каждую меру держит тест в test_turn_measures.py. Вердикт эта работа не выносит."),
);
