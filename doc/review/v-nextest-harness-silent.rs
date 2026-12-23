use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-nextest-harness-silent",
    title: NonEmptyStr::new("Три круга по ветке wt/w-nextest-harness-silent (89344a9, 083458f; правки dc7aa6d и 0b20a3e), перенесено в master одним коммитом 3c2e9ec: цель harness = false без имени в ключе отказывает шаг тестов; находки закрыты"),
    angle: NonEmptyStr::new("Круг 1 по 083458f (база ac31eac): НЕ ГОДНО, P2-1 и три P3 (review-harness). Круг 2 по dc7aa6d: НЕ ГОДНО, P2-2 (review-harness-r2). Круг 3 по 0b20a3e: ГОДНО С ЗАМЕЧАНИЯМИ, одна P3 о текстах (review-harness-r3). Сверено: мутации исполнителя mut-1..7 (harness-silent-logs) и mut-1, mut-2 круга 2 (harness-logs) убиты; полный прогон dacc-cli на 0b20a3e — 2035 прошли, dacc-doc — 16; замер дублей снимками до и после; перевод l-nextest-harness-silent в Resolved и граница в новой l-harness-named-silent (названная цель, молчащая на --list, не запускается; её ловит только пол tests_floor)."),
    work: crate::work::w_nextest_harness_silent,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("3c2e9ec43aa7a9001312951dc1bc166337b6e0f5")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1 P2-1. crates/dacc-cli/src/gate/harness.rs:39-41: голое имя в harness_false_targets молча покрывает цели с этим именем в любом члене и любого вида, в том числе будущие; ручка ослабления это не видит, Dacc-Loosen не нужен; тексты README и upgrade вводят в заблуждение."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта dc7aa6d (перенесено в master коммитом 3c2e9ec): голое имя допустимо только для единственной цели harness = false рабочего пространства, иначе отказ с именем, числом и целями; замена члена/цели голым именем судится как добавление; тексты исправлены; межчленный случай подтверждён кругом 2, остаток внутри члена — P2-2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-1. Доказательство red-before при посадке: мягкий режим на одном коммите содержания засчитывает красным и несобравшуюся сборку (gate_probe.rs::fake_cargo нет на родителе), а журнал красного прогона снят с прежней версии gate_nextest_targets.rs."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Решение: `--red-before` посадки в мягком режиме засчитывает и несобравшуюся сборку, поэтому красное по существу показывает журнал harness-silent-logs/red-final.log: база ac31eac, наложены только gate_nextest_targets.rs и common/gate_probe.rs, основной тест упал, потому что калитка прошла с кодом 0 вместо отказа; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-2. crates/dacc-cli/src/gate/harness.rs:60: мутация `&&` на `||` в `mentions` выживает, любой ключ со значением false метит манифест нечитаемым."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта dc7aa6d (перенесено в master коммитом 3c2e9ec): тест на publish = false и test = false (harness.rs:205-207); мутация mut-5 убита; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-3. Дубли: новые группы только в тестах, числа исполнителя не воспроизведены."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта dc7aa6d (перенесено в master коммитом 3c2e9ec): общий помощник probe_with_config в gate_probe.rs вместо двух tree(); дублей не больше, чем на родителе; снимки dupes-before/after перемерены кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-4. refused_at_the_test_step не отличает новый отказ сверки целей от отказа тестов."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта dc7aa6d (перенесено в master коммитом 3c2e9ec): refused_at_the_test_step не принимает отказ сверки целей, для него refused_by_the_target_check (gate_probe.rs:44-78); новые тесты не вакуумные; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Круг 2 P2-2. Ключ `член/цель` подходил двум целям одного члена с одним именем и разным видом ([[test]] t и [[bench]] t): молчащая цель проходила без ручки."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 0b20a3e (перенесено в master коммитом 3c2e9ec): форма `член/вид/цель` и правило «каждое имя подходит ровно одной цели» для всех трёх форм; совет называет самую узкую форму; проба на тестовой машине и мутации mut-1, mut-2 круга 2 убиты; сверено кругом 3.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 3. crates/dacc-cli/README.md:283 и doc/upgrade/u-1-2-0-harness-targets.rs:8: тексты называют форму `член/вид/цель` только для пары test и bench."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта в коммите переноса 3c2e9ec: тексты говорят о целях разных видов с одним именем в одном члене ([[test]] и [[bench]], [lib] и [[bin]]); порождённые upgrade-steps.txt и блок CHANGELOG пересозданы `cargo dacc emit all`.") },
        },
    ],
    authors: nonempty_str!["Claude Sonnet"],
    decided_at: dacc_core::date!(2026, 12, 23),
);
