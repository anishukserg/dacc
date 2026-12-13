use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-agent-cards",
    title: NonEmptyStr::new("Карточки ролей tools/agent: implementer, reviewer, scout"),
    slice: crate::slice::s_agent_harness,
    origin: WorkOrigin::Toil { justification: NonEmptyStr::new("бриф владельца 2026-12-13 по решениям портфеля D-006 и D-007: обвязка агента вне кода продукта, без архитектурного следа; тексты карточек для хука SubagentStart штаба в tools/agent, крейты продукта не меняются") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("tools/agent/card-implementer.md, card-reviewer.md и card-scout.md, каждая не больше 1 КБ, называют роли то, чем она пользуется в dacc: исполнителю — одна работа w-… на сдачу, r-file-size 500 строк, invariant! с тестом, навигацию cargo dacc find|show|refs|where, тесты cargo dacc run nextest и четыре команды tools/agent; ревьюеру — ревью называет коммит (review-not-durable), суждение о смысле, инвариантах и тестах обоих путей, механику держит гейт; разведчику — сначала навигация dacc, потом rg, сдача «Где смотреть» с файл:строка."),
);
