use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-gate-cycles",
    title: NonEmptyStr::new("Два круга по шагу циклов (2f7abe0, родитель 2e68515; правка 4c70630 и cb89003, затем aa02306 и 2b604b6): скрипт tools/gate/cycles и адаптер rustqual-cycles верны, база в 53 строки сверена независимо, шаг ограничен рёбрами use верхнего уровня файла и это ограничение названо, находки закрыты"),
    angle: NonEmptyStr::new("Круг 1 по 2f7abe0 (родитель 2e68515): НЕ ГОДНО, одна P1 и пять P3 (review-cycles). Проверено. (1) Скрипт tools/gate/cycles прогнан в своём worktree: код 0, stderr пуст, 16 документов; члены берутся из снимка, разбор IFS=<TAB> read совпадает с access::members. Код rustqual не 0 — set -e выходит с ним (gate/extra.rs:96-140); пустой вывод даёт отказ разбора, битый .rs — Warning: Could not parse и отказ refuse_warning. (2) Флаг --config /dev/null по исходнику rustqual (app/setup.rs load_config, config/mod.rs:182-198): явный путь заменяет поиск по предкам, переменных окружения и package.metadata нет; qual:allow(coupling) циклы не снимает (app/coupling_suppressions.rs:1-7). (3) Адаптер gate/baseline_cycles.rs: снимок берётся из дерева шага, набор членов сверяется в обе стороны, повтор члена — отказ; ключ однозначен, потому что циклы — компоненты сильной связности алгоритмом Косараю. Моя мутация «повтор члена не отказ» красная (baseline_cycles_tests.rs:15). (4) Ручки: новый шаг даёт ручку extra step cycles added, коммиту владельца нужен Dacc-Loosen; правка скрипта после него — ручка (loosening-unstated на tools/gate/cycles). (5) Тесты: 10 юнитов, 4 интеграционных, 4 теста скрипта с подставным rustqual; мутации исполнителя честные. (6) Файлы владельца: git apply --check патча OK, база cycles.txt пересчитана независимо (свой разбор вывода скрипта, cmp SAME), 53 строки: cli 37, journal 2, rules 10, scan 2, work 2. (7) Главное: P1-1 по исходнику rustqual 1.8.3 (coupling/graph.rs:49-75) ребро строится только по use верхнего уровня файла с первым сегментом crate; связь путём, use super и use внутри функции шаг не видит; на дереве цикл fold и void в dacc-journal (crates/dacc-journal/src/fold.rs:104 против crates/dacc-journal/src/void.rs:13) не в базе. Решение дирижёра — вариант (а): шаг ограничен рёбрами use, ограничение названо записью l-cycles-use-edges (Accepted), тексты сужены, код адаптера не менялся. Круг 2 по 2f7abe0..cb89003 (4c70630 FIX, cb89003 PLAN): ГОДНО С ЗАМЕЧАНИЯМИ, новых P1 и P2 нет, три P3 (review-cycles-r2). Проверено. (1) P1-1 закрыта: сужены шесть текстов — докблок crates/dacc-cli/src/gate/baseline_cycles.rs:4-7, README crates/dacc-cli/README.md:157-169, CHANGELOG.md:113-118, исход doc/work/w-gate-cycles.rs:11, комментарий патча владельца, запись doc/limitation/l-cycles-use-edges.rs:1-12; исход w-module-cycles-small требует разрыва по смыслу без use и без путей. (2) P3-2: на снимке cb89003 скрипт отдаёт 16 каталогов корня цели, все совпадают со столбцами doc/workspace.tsv; настоящий прогон — код 0, stderr пуст; вывод скрипта, пропущенный через сам cycles_lines, даёт 53 строки, cmp с owner-cycles/cycles.txt SAME; тесты gate_cycles_script.rs:78, :109, :135-145; моя мутация «без среза ./» красная (gate_cycles_script.rs:90). (3) P3-5: растёт Adapter::word (crates/dacc-cli/src/config/extra.rs:74-80), сверено по отчётам cargo dupes — копии нет. (4) Слабость IFS=<TAB> read, названная исполнителем, в семантике sh реальна, но недостижима: снимок порождает emit workspace, его свежесть сверяет калитка, корень цели непуст (crates/dacc-cli/src/workspace.rs:257-276), подряд идущих табуляций в снимке нет; находкой не считается. (5) git apply --check патча на cb89003 OK, новых expect и allow нет, размеры файлов не больше 500 строк. Не проверялось. Круг 1: полная калитка, nextest и clippy (взяты логи исполнителя); find-dup-defs и cargo dupes (сверены файлы до и после); обходы с умыслом — подмена rustqual в PATH, каталог модуля с именем target или с точкой, #[path] на файл вне каталога члена, символические ссылки; поведение rustqual на #[path]-модулях и вложенных mod. Круг 2: полная калитка с патчем владельца, nextest и clippy (логи исполнителя); мутации mut-1 и mut-2 исполнителя (прочитаны диффы и логи); cargo dupes и find-dup-defs (сверены отчёты); поведение rustqual на корне цели вне каталога члена ([lib] path = ../x.rs)."),
    work: crate::work::w_gate_cycles,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("17ba6c5fe309c5bebbaf3219192265e89dfa5e01")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P1] Круг 1, P1-1. Шаг не видит рёбер, записанных путём, а не use: rustqual 1.8.3 строит ребро только по use верхнего уровня файла с первым сегментом crate (coupling/graph.rs:49-75); цикл fold и void в dacc-journal (crates/dacc-journal/src/fold.rs:104 crate::void::resolve путём, crates/dacc-journal/src/void.rs:13 use crate::fold) не в базе, а исход tools/gate/cycles:25 и doc/work/w-gate-cycles.rs:11 обещали отказ на любом цикле."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта решением (а): 4c70630 (запись l-cycles-use-edges в Accepted, тексты README, CHANGELOG 1.2.0 и докблок baseline_cycles.rs сужены) и cb89003 (исходы w-gate-cycles и w-module-cycles-small); комментарий патча владельца сужен дирижёром; код адаптера не менялся. Круг 2 сверил все шесть текстов и запись, других обещаний на любом цикле не нашёл.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-1. Комментарий tools/gate/cycles:3-4 говорил, что документ идёт в одну строку, а rustqual печатает JSON отступами (json/mod.rs:79)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4c70630: комментарий называет отчёт многострочным, документы идут подряд (tools/gate/cycles:3-5); круг 2 сверил.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-2. У некорневого члена rustqual обходил весь каталог, и tests, examples, benches и build.rs становились псевдомодулями (tools/gate/cycles:21-23); модуль src/tests.rs или src/build.rs склеился бы с ними и дал ложный цикл."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4c70630: скрипт берёт каталог корня цели из третьего столбца снимка, пустой столбец — отказ; тесты every_member_gets_a_document_with_the_report_of_its_directory и a_member_without_the_root_column_refuses_the_script (gate_cycles_script.rs:78, :109, :135-145); мутации исполнителя mut-1 (каталог члена) и mut-2 (пустой столбец не отказ) красные, моя мутация без среза ./ красная; база побайтно равна owner-cycles/cycles.txt (cmp SAME, 53 строки).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-3. Скрипт читает жёсткий путь doc/workspace.tsv (tools/gate/cycles:27), а адаптер — config.doc; в README скрипт подан как образец (README:155)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4c70630: комментарий скрипта (tools/gate/cycles:8-9) и README (crates/dacc-cli/README.md:170-172) говорят, что путь снимка задан проектом; при расхождении адаптер откажет, слепоты нет.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-4. CHANGELOG.md:116-118 говорил, что отказ без coupling ловит выключенный анализ и битый rustqual.toml, а с --config /dev/null файл настройки не читается."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4c70630: CHANGELOG.md:122-125, baseline_cycles.rs:14-17 и README:163-165 называют, от чего страхует отказ — правка скрипта и отчёт без анализа связей (битый .rs); остаток довода в исходе закрыт кругом 2, P3-c.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-5. В отчётах cargo dupes число точных строк выросло с 5658 до 5659 при тех же 215 и 127 группах."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принята без правки: лишняя строка — ветка RustqualCycles в Adapter::word (crates/dacc-cli/src/config/extra.rs:74-80), метод вырос с 6 до 7 строк и перешёл из группы 1027450685dce8eb в fd423b4066e0035b; копии нового кода нет, сверено по отчётам до и после.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2, P3-a. CHANGELOG.md:118 — строка в 155 знаков, не перенесена, тогда как соседние идут около 96-100."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта aa02306: абзац адаптера перелит по ширине соседних строк, слова не менялись; emit all --check fresh, GATE OK.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2, P3-b. Комментарий tools/gate/cycles:20-23 не называл случаи корня: корень - (пакет без lib и bin) даёт каталог члена с псевдомодулями tests и build, а член . с корнем lib.rs — всё дерево; в снимке dacc таких членов нет, а README подаёт скрипт как образец (README:155)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта aa02306 по решению дирижёра (круг 2, п. 3): одна фраза в комментарии скрипта, код не менялся; проект, у которого такие члены есть, добавляет отказ; GATE OK (16 of 16, extra 2 of 2).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2, P3-c. В исходе doc/work/w-gate-cycles.rs:11 остался довод в скобках «так ловятся отключённый анализ связей и битая настройка»; с --config /dev/null это больше не ловится."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 2b604b6: скобка заменена на «так ловятся правка скрипта и отчёт без анализа связей», остальной текст исхода не тронут; GATE OK (records tier 14 of 14).") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 22),
);
