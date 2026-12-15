//! Документы самого DACC: решения, спецификации, план работ и журнал.
//!
//! Методология, применённая к себе: решения о том, как устроен DACC, и
//! работа над ним ведутся по правилам DACC. Это первое её испытание — и
//! первое место, где несоблюдение собственных правил стало бы видно
//! немедленно.
//!
//! Все типы документов лежат в одном крейте (решение 11): `adr/`, `rfc/`,
//! `thrust/`, `slice/`, `work/`, `journal/` и таксономия. Внутри крейта
//! документы ссылаются друг на друга путями `crate::`. Знание и план разделяет
//! схема, а не граф крейтов: в решении нет поля для ссылки на работу.
//!
//! Правило плана (решение 5): единицы работы заводятся только на текущие
//! срезы, не больше пяти на срез. Состояния у записей нет: по инварианту 3
//! состояние — свёртка журнала `journal/` при сборке (решение 15), доступная
//! как `WORK_STATES` и `CLOSED_SLICES`.
//!
//! Выводимое и проза разделены явно (работа w-derived-prose): порядковые
//! номера, статусы и счётчики порождает скан — это модули `ordinals`,
//! `statuses` и `counts`, и та же граница названа машинно в константах
//! `DERIVED_BY_SCAN` и `PROSE_UNDER_REVIEW`. Смысловая проза записей
//! остаётся предметом ревью: она не выводится и сканом не проверяется.

// Нестабильные возможности запрещены и в doctest: lints манифеста на них не
// распространяются, а атаки выполняются под RUSTC_BOOTSTRAP (решение 12).
#![doc(test(attr(forbid(unstable_features))))]

// Правила о форме дерева проверяются при сборке крейта (решение 60, работа w-file-size-rule).
dacc_rules_macro::check_crate!();

pub mod taxonomy;
pub mod upgrade_steps;

// Порождается build.rs: один файл подключает всё порождённое — модули документов, константы
// ссылок, списки, константные проверки классификации, выводимые номера и статусы, свёртку
// журнала, разметку кода и снимок рабочего пространства. Новый порождаемый файл этой строки не
// меняет (решение 76).
include!(concat!(env!("OUT_DIR"), "/dacc-registry.rs"));

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;

    /// Непустота авторов и инвариантов обеспечена типом; здесь проверяется
    /// только то, чего тип не выражает: реестры не пусты, у записей есть
    /// заголовки.
    #[test]
    fn registries_are_not_empty() {
        assert!(!ALL.is_empty(), "реестр решений пуст");
        assert!(!ALL_SPECS.is_empty(), "реестр спецификаций пуст");
        for (_, d) in ALL {
            assert!(!d.title.trim().is_empty(), "решение без заголовка");
        }
        for (_, s) in ALL_SPECS {
            assert!(!s.title.trim().is_empty(), "спецификация без заголовка");
        }
    }

    /// Не больше пяти единиц работы на срез. Сила — по требованию: это тест,
    /// а не тип, и держится он тем, что тесты запускают.
    #[test]
    fn work_is_planned_within_wip() {
        for s in ALL_SLICES {
            let n = ALL_WORK.iter().filter(|w| w.slice.as_str() == s.id).count();
            assert!(
                n <= 5,
                "срез «{}» несёт {n} единиц работы",
                s.title.as_str()
            );
        }
    }

    /// Свёртка журнала даёт состояние каждой работе плана.
    #[test]
    fn every_work_has_a_state_from_the_journal() {
        assert_eq!(WORK_STATES.len(), ALL_WORK.len());
    }

    /// Дорожная карта (решение 21) порождается скомпилированным реестром и
    /// несёт коммит сборки; она непуста и разворачивает хотя бы одно
    /// направление. Коммит задан тестом, а не `COMMIT` сборки: у дерева вне git
    /// (выгрузка на тестовой машине, пакет крейта) реестр не знает коммита, и
    /// оба прогона проверяют одно и то же — обе строки карты.
    #[test]
    fn roadmap_renders_the_plan() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let render = |commit: &str| {
            dacc_work::roadmap::render_roadmap(
                ALL_THRUSTS,
                ALL_SLICES,
                ALL_WORK,
                WORK_STATES,
                CLOSED_SLICES,
                commit,
            )
        };
        let unknown = render("");
        assert!(
            unknown.contains("Built from an unknown commit."),
            "{unknown}"
        );
        let known = render(sha);
        assert!(
            known.contains(&format!("Built from commit `{sha}`.")),
            "{known}"
        );
        assert!(known.contains("## t-honest-guarantees —"), "{known}");
    }

    /// Экспорт (решение 21): JSON графа и XML среза непусты и несут версию.
    #[test]
    fn export_renders_json_and_xml() {
        let json = dacc_access::export_graph(
            ALL,
            ALL_SPECS,
            ALL_THRUSTS,
            ALL_SLICES,
            ALL_WORK,
            WORK_STATES,
            CLOSED_SLICES,
            COMMIT,
        );
        assert!(json.contains("\"schema\": \"dacc-registry\""), "{json}");
        assert!(json.contains("\"id\": \"adr-2026-021\""), "{json}");

        let xml = dacc_access::export_slice(ALL, ALL_SPECS, "проекция", COMMIT);
        assert!(xml.contains("<registry version="), "{xml}");
        assert!(xml.contains("<decision id=\"adr-2026-021\""), "{xml}");
    }

    /// Предел текста how записи upgrade в байтах (решение 76): проект при
    /// обновлении читает только то, что от него требуется.
    const HOW_LIMIT: usize = 900;

    /// Версия `major.minor.patch` числами; нечитаемая — `None`.
    fn version(text: &str) -> Option<(u64, u64, u64)> {
        let mut parts = text.split('.').map(|part| part.parse::<u64>().ok());
        let found = (parts.next()??, parts.next()??, parts.next()??);
        parts.next().is_none().then_some(found)
    }

    /// Нарушения предела записей upgrade: как идентификатор, версия, текст how и
    /// действие. У записи с `to` не ниже 1.1 how не длиннее предела; запись 1.0 и
    /// новее размечена, то есть не `Unmarked`. Записи 0.x не судятся: они старше
    /// решения, и их текст не меняется.
    fn upgrade_faults(records: &[(&str, &str, &str, dacc_work::UpgradeAction)]) -> Vec<String> {
        let mut faults = Vec::new();
        for (id, to, how, action) in records {
            let Some(at) = version(to) else {
                faults.push(format!("{id}: to = {to} is not major.minor.patch"));
                continue;
            };
            if at >= (1, 1, 0) && how.len() > HOW_LIMIT {
                faults.push(format!(
                    "{id}: how is {} bytes, the limit is {HOW_LIMIT}",
                    how.len()
                ));
            }
            if at >= (1, 0, 0) && *action == dacc_work::UpgradeAction::Unmarked {
                faults.push(format!("{id}: no action, mark it Required or None"));
            }
        }
        faults
    }

    /// Реестр держит предел: как у каждой записи 1.1 и новее не длиннее 900 байт,
    /// и каждая запись 1.0 и новее размечена. Для чужих проектов это не отказ
    /// калитки: их записи upgrade — их дело (решение 76).
    #[test]
    fn upgrade_records_keep_the_limit_and_are_marked() {
        let records: Vec<_> = ALL_UPGRADES
            .iter()
            .map(|record| {
                (
                    record.id,
                    record.to.as_str(),
                    record.how.as_str(),
                    record.optional.action,
                )
            })
            .collect();
        assert!(
            records.iter().any(|record| record.1 == "1.1.0"),
            "в реестре нет записей 1.1: проверка пуста"
        );
        let faults = upgrade_faults(&records);
        assert_eq!(faults.len(), 0, "{}", faults.join("\n"));
    }

    /// Предел точный и считается в байтах: 900 проходит, 901 нет, кириллица
    /// считается по два байта.
    #[test]
    fn the_limit_is_exact_and_counts_bytes() {
        use dacc_work::UpgradeAction::None as Quiet;
        let ok = "a".repeat(900);
        let over = "a".repeat(901);
        assert_eq!(upgrade_faults(&[("u-ok", "1.1.0", &ok, Quiet)]).len(), 0);
        let faults = upgrade_faults(&[("u-over", "1.1.0", &over, Quiet)]);
        assert_eq!(faults.len(), 1, "{faults:?}");
        assert!(faults[0].contains("901 bytes"), "{faults:?}");
        let cyrillic_ok = "я".repeat(450);
        let cyrillic_over = "я".repeat(451);
        assert_eq!(
            upgrade_faults(&[("u-ok", "1.1.0", &cyrillic_ok, Quiet)]).len(),
            0
        );
        assert_eq!(
            upgrade_faults(&[("u-over", "1.1.0", &cyrillic_over, Quiet)]).len(),
            1
        );
    }

    /// Запись 1.1 и новее без пометки действия — нарушение; версии сравниваются
    /// числами (1.10 позже 1.1); записи 1.0 длинный how разрешён, 0.x не судятся.
    #[test]
    fn an_unmarked_or_too_long_record_is_a_fault_from_the_decided_version() {
        use dacc_work::UpgradeAction::{Required, Unmarked};
        let long = "a".repeat(5000);
        assert_eq!(upgrade_faults(&[("u-a", "1.1.0", "h", Unmarked)]).len(), 1);
        assert_eq!(upgrade_faults(&[("u-b", "1.0.0", "h", Unmarked)]).len(), 1);
        assert_eq!(upgrade_faults(&[("u-c", "0.6.0", "h", Unmarked)]).len(), 0);
        assert_eq!(
            upgrade_faults(&[("u-d", "1.0.0", &long, Required)]).len(),
            0
        );
        assert_eq!(
            upgrade_faults(&[("u-e", "0.9.0", &long, Unmarked)]).len(),
            0
        );
        assert_eq!(
            upgrade_faults(&[("u-f", "1.10.0", &long, Required)]).len(),
            1
        );
        assert_eq!(upgrade_faults(&[("u-g", "v1", "h", Required)]).len(), 1);
    }

    /// Шаги повышения версии, поставляемые с инструментом, не расходятся с `doc/upgrade`:
    /// файл `crates/dacc-cli/upgrade-steps.txt` — те же записи подряд. Его порождает бинарь
    /// `export` вместе с сайтом (`regen_command`); запись, изменённая без перепорождения,
    /// краснит этот тест, и сообщение называет запись и команду, которая исправляет файл.
    /// Файл не в `derived_paths` (он входит в бинарь), поэтому тест идёт на ярусе коммита.
    #[test]
    fn shipped_upgrade_steps_are_fresh() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("корень репозитория");
        let records = upgrade_steps::read_records(&root.join(upgrade_steps::RECORDS_DIR))
            .expect("записи doc/upgrade читаются");
        assert_eq!(
            records.len(),
            ALL_UPGRADES.len(),
            "файлы doc/upgrade и записи upgrade! реестра разошлись по числу"
        );
        let shipped =
            fs::read_to_string(root.join(upgrade_steps::SHIPPED_PATH)).unwrap_or_else(|error| {
                panic!(
                    "{} не прочитан: {error}; файл порождается: cargo dacc emit all",
                    upgrade_steps::SHIPPED_PATH
                )
            });
        if let Some(problem) = upgrade_steps::stale(&shipped, &records) {
            panic!("{problem}");
        }
    }

    /// Сайт (решение 21) не расходится с реестром: порождённый из констант
    /// Markdown совпадает с закоммиченным site/src/.
    #[test]
    fn site_is_fresh() {
        let site = dacc_access::render_site(ALL, ALL_SPECS);
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("корень репозитория")
            .join("site/src");
        let summary = fs::read_to_string(root.join("SUMMARY.md")).expect("SUMMARY.md закоммичен");
        assert_eq!(site.summary, summary, "SUMMARY.md разошёлся с реестром");
        for (path, content) in &site.pages {
            let committed = fs::read_to_string(root.join(path))
                .unwrap_or_else(|_| panic!("страница {path} закоммичена"));
            assert_eq!(*content, committed, "страница {path} разошлась с реестром");
        }
    }
}
