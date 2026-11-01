use crate::taxonomy::Subsystem;
use dacc_core::{taxon, BlastRadius, NonEmptyStr};
use dacc_work::WorkOrigin;

dacc_work::work!("w-usage-turn-measures",
    title: NonEmptyStr::new("Замеры по ходам в анализаторе журналов сессий"),
    slice: crate::slice::s_agent_measure,
    origin: WorkOrigin::Decision(crate::adr::adr_2026_073),
    taxon: taxon!(Subsystem, Cli),
    radius: BlastRadius::Local,
    outcome: NonEmptyStr::new("Замеры, на которых держатся решения 73 и 74 и сравнение после прогона поезда, лежат в дереве: новый скрипт tools/agent-usage/turn_measures.py считает по журналам Claude Code чтение кэша по виду предшествующего шага, навигационные ходы и вызовы на ход по неделям, цепочки и рискованные формы, сбросы кэша и срок записи, запуски cargo; каталог журналов и дата — аргументы, зашитых путей нет. analyze.py не меняется, его байты нужны для сравнения с базовой линией. Числа на настоящих журналах совпадают со снятыми 2026-11-02, кроме мест, где разбор кавычек и конвейера исправил счёт: запуски cargo 829→812, подстановки 96→38, операций на навигационный ход в неделю 43 с 1,70 до 1,66."),
);
