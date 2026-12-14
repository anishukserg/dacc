use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-test-tools-prereq",
    title: NonEmptyStr::new("Первый круг по e8aea48: доработать — init_e2e и toil_landing_e2e по-прежнему падают без cargo-deny на шаге deny полного яруса (PATH оболочки без подставного каталога), прогон-доказательство их не включал; ещё три низкие находки"),
    angle: NonEmptyStr::new("Читано: git show e8aea48 по всем 8 файлам против e8aea48^, outcome doc/work/w-test-tools-prereq.rs, пункт «Шестое» doc/adr/adr-2026-083.rs, шаг deny калитки crates/dacc-cli/src/gate/sequence.rs:165-181 и installed в crates/dacc-cli/src/gate/runner.rs:65-72, все тесты dacc-cli со своим PATH (grep (\"PATH\" по crates/dacc-cli/tests). Доказательства автора: prereq-before.log и prereq-after.log, prereq-nonextest.raw — прогоны одного фильтра из 21 бинаря (prereq-env/filter), prereq-full.out — 2907 тестов без сведений об окружении. Пробы: cargo с внешней подкомандой, печатающей PATH, показывает, что cargo кладёт $CARGO_HOME/bin впереди PATH детей, — проба без cargo-deny только в PATH пуста, нужен CARGO_HOME без него (tools/agent/test ищет так же, как cargo). Окружение /tmp/rv-prereq: CARGO_HOME с bin без cargo-deny и cargo-dacc, registry ссылкой, PATH без ~/.cargo/bin; бинари тестов из e8aea48 запущены напрямую: gate_export_lock 2/2, gate_attack_log 6/6, tool_tree_compat_e2e 1/1 зелёные, init_e2e и toil_landing_e2e красные на GATE FAIL: cargo-deny is not installed [start-error] в work done w-adopt-dacc. Проверено и верно: подмена PATH в TempRepo::command (common/mod.rs:132) действует на всех детей, включая git и его хуки, свой PATH теста её заменяет, и red_before.rs:147 кладёт её сам; refuse_if_missing не срабатывает в gate_nextest_tool.rs:117-125 и других тестах отказа без инструмента — у них свой PATH, а в init_refusals.rs:289-299 другая строка; молчаливых пропусков нет — require_tool и refuse_if_missing падают, а не возвращаются; лимит 500 строк соблюдён."),
    work: crate::work::w_test_tools_prereq,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("e8aea4808f72b31c6e50b22a67c28c67f63d3700")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[средняя] Outcome не достигнут для двух тестов полного яруса: init_e2e и toil_landing_e2e гоняют work done через оболочку с PATH из crates/dacc-cli/tests/init_support/mod.rs:234-241 (path_with_tool строит PATH из PATH процесса теста, без каталога подставных инструментов), а shell (init_support/mod.rs:277) ставит его ребёнку поверх TempRepo::command. Сценарий: машина без cargo-deny — DACC_EXECUTOR=a-owner cargo dacc work done w-adopt-dacc … отвечает GATE FAIL: cargo-deny is not installed [start-error] / WORK REFUSED [full-tier-failed], тест падает общим assert_eq в ok (init_e2e.rs:61, toil_landing_e2e.rs:54) — ровно исходный дефект. Проба: бинари тестов из e8aea48, CARGO_HOME=/tmp/rv-prereq/home без cargo-deny, PATH без ~/.cargo/bin. Прогон-доказательство их не видел: фильтр prereq-env/filter из 21 бинаря их не включает. Заодно неверна строка tools/agent/test:9 «cargo-deny тестам не нужен». Исправить: path_with_tool начинать с repo.path_with_fake_tools(), прогнать с CARGO_HOME без cargo-deny весь набор, а не фильтр."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Подставной cargo-deny стоит первым в PATH всегда, не только без настоящего (crates/dacc-cli/tests/common/mod.rs:108,132; tools.rs:129-130), и отвечает нулём на любые аргументы. На машине с cargo-deny сценарии во временном репозитории раньше исполняли настоящий cargo deny с аргументами шага (crates/dacc-cli/src/gate/sequence.rs:174-179: --manifest-path, --config, --frozen check), теперь ни один тест набора их не проверяет: правка, которая сломает вызов (потеряет check или --config), останется зелёной во всех тестах и всплывёт только в полной калитке самого dacc, которая идёт тем же кодом. Детерминизм подмены оправдан; исправить: подмена пишет argv в файл сценария, и один тест полного яруса сверяет форму вызова."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Отказ одной строкой без cargo-nextest покрывает не все тесты, которым nextest нужен: refuse_if_missing подключён только в tool_run без своего PATH (crates/dacc-cli/tests/common/mod.rs:280-282), в tool_in (mod.rs:301) и в red_before.rs:166. Тесты со своим PATH и настоящей проверкой installed(NEXTEST) калитки (sequence.rs:75-79) — gate_attack_log, gate_export_lock (подставной cargo, но cargo-nextest --version настоящий) и оболочечные init_e2e, toil_landing_e2e, tool_tree_compat_e2e — под cargo test без nextest падают общим assert_eq на коде с длинным выводом, а не строкой с именем инструмента. Исправить: refuse_if_missing в ok() init_support и после tool_env в этих файлах, либо require_tool в их построителях."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Второй обход PATH в тестах: installed (crates/dacc-cli/tests/common/tools.rs:148-151) повторяет which (crates/dacc-cli/tests/common/gate_probe.rs:60-65) — тот же split_paths и is_file. Исправить: installed через общий поиск, который возвращает Option<PathBuf>, а which — его expect."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 14),
);
