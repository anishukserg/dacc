use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-review-binding-through",
    title: NonEmptyStr::new("Граница привязки ревью для истории: приземления до правила 79 проходят пересмотр"),
    slice: crate::slice::s_1_1_0_review_history,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_080),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Contract,
    outcome: NonEmptyStr::new("Приземление, записанное в журнал до границы review_binding_through, не судится по привязке ревью к дереву при пересмотре (pre-push, CI, gate --journal-only), если граница приземлена держателем права loosen; все остальные проверки приземления остаются, новое приземление границей не прощается, а введение и перенос границы вперёд — ослабление с трейлером Dacc-Loosen. История из 39 приземлений по снимкам проходит пересмотр на чистом клоне, и граница названа ограничением l-review-binding-history."),
);
