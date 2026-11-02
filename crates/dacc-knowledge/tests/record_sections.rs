//! Форма записей слоя знания (ADR-2026-076): обязательные поля пишутся в
//! литерале, необязательные — отдельной секцией после `;`, и запись без секции
//! собирается как прежде. Макросы `adr!`, `rfc!`, `invariant!` и `review!`
//! принимают пять написаний — без `;`, с хвостовой запятой, с пустой секцией, с
//! запятой перед `;` и с запятой после секции — и несут структуру
//! необязательных полей.

use dacc_core::{nonempty_str, NonEmptyStr, RfcRef, WorkRef};
use dacc_knowledge::{Breaking, DocStatus, InvariantStatus, Reviewed, Reviewer};

dacc_core::declare_channels! { Public }

/// Пять написаний записи одним макросом. У `adr!` и `rfc!` идентификатора нет:
/// запись называет файл, поэтому среди полей `id` нет и сверять нечего, кроме
/// секции необязательных полей.
macro_rules! forms {
    ($name:ident, $macro:ident, $record:ident, $optional:ident,
     [$($head:literal,)?] [$($field:ident : $value:expr),* $(,)?]) => {
        mod $name {
            use super::*;

            mod plain {
                use super::*;
                dacc_knowledge::$macro!($($head,)? $($field: $value),*);
            }
            mod trailing_comma {
                use super::*;
                dacc_knowledge::$macro!($($head,)? $($field: $value,)*);
            }
            mod empty_section {
                use super::*;
                dacc_knowledge::$macro!($($head,)? $($field: $value),*;);
            }
            mod comma_before_section {
                use super::*;
                dacc_knowledge::$macro!($($head,)? $($field: $value,)*;);
            }
            mod comma_after_section {
                use super::*;
                dacc_knowledge::$macro!($($head,)? $($field: $value),*;,);
            }

            #[test]
            fn every_form_builds_the_record_with_its_optional_section() {
                let records: [&'static dacc_knowledge::$optional; 5] = [
                    &plain::$record.optional,
                    &trailing_comma::$record.optional,
                    &empty_section::$record.optional,
                    &comma_before_section::$record.optional,
                    &comma_after_section::$record.optional,
                ];
                for optional in records {
                    assert_eq!(
                        format!("{optional:?}"),
                        format!("{:?}", dacc_knowledge::$optional::NONE)
                    );
                }
            }
        }
    };
}

forms!(adr, adr, DECISION, ArchitectureDecisionOptional, [] [
    title: "решение", status: DocStatus::Active, subsystems: &[], channel: channel::Public,
    context: "почему", decision: "что", trade_offs: &[], constraints: &[],
    authors: nonempty_str!["автор"], decided_at: dacc_core::date!(2026, 11, 2),
    breaking: Breaking::No, introduces_norm: false, code_refs: &[], related_rfcs: &[]]);
forms!(rfc, rfc, SPEC, DomainSpecificationOptional, [] [
    title: "спецификация", status: DocStatus::Active, target: &[], channel: channel::Public,
    goal: "цель", input_contract: "вход", output_contract: "выход",
    invariants: nonempty_str!["держится"], authors: nonempty_str!["автор"],
    decided_at: dacc_core::date!(2026, 11, 2), decided_by: &[], introduces_norm: false]);
forms!(invariant, invariant, INVARIANT, InvariantOptional, ["i-form",] [
    specification: RfcRef::__from_scan("rfc-form"), status: InvariantStatus::Planned,
    statement: NonEmptyStr::new("держится"), rationale: "почему", enforced_by: &[], tests: &[]]);
forms!(review, review, REVIEW, ReviewOptional, ["v-form",] [
    title: NonEmptyStr::new("чтение"), angle: NonEmptyStr::new("угол"), work: WorkRef::__from_scan("w-form"),
    reviewer: Reviewer::Outside { name: NonEmptyStr::new("посторонний") }, reviewed: Reviewed::Unbound,
    findings: &[], authors: nonempty_str!["читатель"], decided_at: dacc_core::date!(2026, 11, 2)]);
