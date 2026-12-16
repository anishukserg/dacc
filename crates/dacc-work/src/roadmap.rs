//! Дорожная карта — первая проекция реестра (решение 21): Markdown из
//! скомпилированного реестра, а не из повторного разбора. Проекция не может
//! разойтись с кодом, потому что данные берутся из констант, уже проверенных
//! компилятором.

use crate::{Slice, Thrust, WorkItem, WorkState};
use dacc_core::{SliceRef, WorkRef};
use std::fmt;

/// Дописывает форматированную строку с переводом строки; запись в `String` не отказывает.
fn putln(out: &mut String, args: fmt::Arguments<'_>) {
    out.push_str(&args.to_string());
    out.push('\n');
}

/// Рендерит направления, их срезы с признаком закрытия и работы с состояниями
/// журнала одним документом Markdown. `commit` — коммит, из которого собран
/// реестр; пустая строка отображается как неизвестный.
#[must_use]
pub fn render_roadmap(
    thrusts: &[&Thrust],
    slices: &[&Slice],
    work: &[&WorkItem],
    states: &[(WorkRef, WorkState)],
    closed: &[SliceRef],
    commit: &str,
) -> String {
    let mut out = String::from("# Roadmap\n\n");
    if commit.is_empty() {
        out.push_str("Built from an unknown commit.\n");
    } else {
        putln(&mut out, format_args!("Built from commit `{commit}`."));
    }

    let mut thrusts: Vec<&&Thrust> = thrusts.iter().collect();
    thrusts.sort_by_key(|t| t.id);
    for thrust in thrusts {
        putln(
            &mut out,
            format_args!("\n## {} — {}\n", thrust.id, thrust.title.as_str()),
        );
        putln(&mut out, format_args!("{}\n", thrust.outcome.as_str()));

        let mut own: Vec<&&Slice> = slices
            .iter()
            .filter(|s| s.thrust.as_str() == thrust.id)
            .collect();
        own.sort_by_key(|s| s.id);
        for slice in own {
            let suffix = if closed.iter().any(|c| c.as_str() == slice.id) {
                " — closed"
            } else {
                ""
            };
            putln(
                &mut out,
                format_args!("\n### {} — {}{}\n", slice.id, slice.title.as_str(), suffix),
            );
            putln(&mut out, format_args!("{}\n", slice.outcome.as_str()));

            let mut items: Vec<&&WorkItem> = work
                .iter()
                .filter(|w| w.slice.as_str() == slice.id)
                .collect();
            items.sort_by_key(|w| w.id);
            let has_items = !items.is_empty();
            for item in items {
                let state = states
                    .iter()
                    .find(|(r, _)| r.as_str() == item.id)
                    .map_or(WorkState::Planned, |(_, s)| *s);
                putln(
                    &mut out,
                    format_args!("- {} {} — {}", item.id, item.title.as_str(), state.name()),
                );
            }
            if has_items {
                out.push('\n');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::WorkOrigin;
    use dacc_core::{BlastRadius, NonEmptyStr, RfcRef, ThrustRef};

    dacc_core::declare_taxonomy! { Subsystem => [Core] }

    #[test]
    fn renders_thrusts_slices_and_work_states() {
        let thrust = Thrust {
            id: "t-001",
            title: NonEmptyStr::new("Направление"),
            outcome: NonEmptyStr::new("Исход направления"),
            optional: crate::ThrustOptional::NONE,
        };
        let slice = Slice {
            id: "s-003",
            title: NonEmptyStr::new("Срез"),
            thrust: ThrustRef::__from_scan("t-001"),
            outcome: NonEmptyStr::new("Исход среза"),
            specification: RfcRef::__from_scan("rfc-2026-001"),
            max_radius: BlastRadius::Crate,
            optional: crate::SliceOptional::NONE,
        };
        let work = WorkItem {
            id: "w-007",
            title: NonEmptyStr::new("Работа"),
            slice: SliceRef::__from_scan("s-003"),
            origin: WorkOrigin::Toil {
                justification: NonEmptyStr::new("рутина"),
            },
            taxon: Subsystem::Core,
            radius: BlastRadius::Local,
            outcome: NonEmptyStr::new("готово"),
            optional: crate::WorkItemOptional::NONE,
        };
        let states = [(WorkRef::__from_scan("w-007"), WorkState::Started)];
        let closed = [SliceRef::__from_scan("s-003")];

        let out = render_roadmap(&[&thrust], &[&slice], &[&work], &states, &closed, "abc123");
        assert!(out.contains("Built from commit `abc123`."), "{out}");
        assert!(out.contains("## t-001 — Направление"), "{out}");
        assert!(out.contains("### s-003 — Срез — closed"), "{out}");
        assert!(out.contains("- w-007 Работа — started"), "{out}");
    }
}
