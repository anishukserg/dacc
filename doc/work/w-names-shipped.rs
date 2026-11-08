use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-names-shipped",
    title: NonEmptyStr::new("Крейты, уходящие на crates.io, свободны от имён закрытых проектов и скопированного из их журналов"),
    slice: crate::slice::s_1_1_0_private_names,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_081),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("Каждый файл, который cargo package --list называет для любого из 11 публикуемых крейтов (dacc, dacc-access, dacc-cli, dacc-core, dacc-derive, dacc-journal, dacc-knowledge, dacc-rules, dacc-rules-macro, dacc-scan, dacc-work), не содержит имён закрытых проектов владельца и содержимого, скопированного из их журналов: настоящих имён тестов и путей крейтов, имён переменных окружения, строк журналов, списков членов; имена файлов тестов, названных именем проекта, заменены алиасами (pilot_a_gate_*.rs); crates/dacc-cli/upgrade-steps.txt порождён из исправленных записей doc/upgrade командой cargo dacc emit all; тесты разбора сохраняют силу: формат строк и счёт прежние, меняются только идентификаторы, ни одно утверждение не ослаблено."),
);
