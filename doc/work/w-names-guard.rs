use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-names-guard",
    title: NonEmptyStr::new("Страж имён: список включён с исключением границы, обход проверки истории закрыт"),
    slice: crate::slice::s_1_1_0_private_names,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_081),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Локальный список .git/info/dacc-external-names включён: он содержит общее начало имён пилотов A, C и E (а не только их полные имена), имя пилота B и имя инструмента D (пять проектов решения 81: пилоты A, B, C, E и инструмент D); шаг калитки external names судит дерево и находит сокращённую форму — голое общее начало в имени крейта, члена или id правила, — pre-push судит историю новых коммитов; исключение названо ровно тремя идентификаторами границы решения 81 и их формами пути, ничего шире; обход git grep -I атрибутом * -diff в history_is_clean (crates/dacc-cli/src/hooks/pre_push.rs) закрыт тестом, красным до правки; включение стоит после push существующей истории владельцем: до него pre-push отказал бы на старых коммитах с именами."),
);
