use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-gate-color",
    title: NonEmptyStr::new("Цвет в окружении ломает калитку: CARGO_TERM_COLOR=always даёт отказ шага атак"),
    slice: crate::slice::s_1_2_0_gate_color,
    origin: WorkOrigin::Defect { specification: crate::rfc::rfc_2026_002, violated: NonEmptyStr::new("Калитка судит дерево одинаково при любом окружении: неизменное дерево не получает отказа из-за настроек вывода пользователя") },
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Crate,
    outcome: NonEmptyStr::new("build_env калитки задаёт CARGO_TERM_COLOR=never — его получают cargo-шаги, атаки, добавочные шаги и удалённый шаг тестов; удалённый скрипт задаёт его после env-файла машины. Тест, красный до правки: добавочный шаг печатает CARGO_TERM_COLOR, калитка под CARGO_TERM_COLOR=always — шаг видит never. Обещание «дайджест читает цветной журнал» сохранено тестом с цветом от фальшивого инструмента. Запись upgrade 1.2.0 о журналах без цвета."),
);
