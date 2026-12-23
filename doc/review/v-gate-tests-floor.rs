use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-gate-tests-floor",
    title: NonEmptyStr::new("Два круга по ветке wt/w-gate-tests-floor (9e42e0c, затем 287462b и 56d43b9), перенесено в master одним коммитом 388c5b8: пол числа тестов tests_floor в калитке; находки закрыты"),
    angle: NonEmptyStr::new("Содержание сжато в один коммит решением владельца, дерево совпадает с b78fbb9, по которому шли круги. Круг 1 по 9e42e0c (родитель dcba7dd): НЕ ГОДНО, две P2 и пять P3 (review-floor). Круг 2 по 287462b: ГОДНО С ЗАМЕЧАНИЯМИ, одна P3 и замечание о gate.rs:89-93 (review-floor-r2). Сверено: мутации исполнителя mut-1..4 и fix1-mut-1..3; мутация ревьюера `&& !self.full` убита; полный прогон — 3290 тестов при поле 3286 (3290 ≥ 3286); пробы nextest.toml ревьюера круга 2 (флаг вывода, число при immediate и final). Работа НЕ закрывает l-nextest-harness-silent: цель harness = false в число не входила и пол её не ловит; закроет w-nextest-harness-silent."),
    work: crate::work::w_gate_tests_floor,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("388c5b8cc2269898ac08fd89dc6db0518cb62daf")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1 P2-1. crates/dacc-cli/src/gate/cargo_steps.rs:193: пол на посадке и `gate --full` не держит ни один тест; мутация `&& !self.full` выживает (42 теста прошли), а в dacc.toml дерева стоит commit_test_profile = \"fast\", так что пол работает только на посадке."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта e0a9cfd (в master — 388c5b8): полный прогон и посадка сверяют пол и при заданном профиле коммита, тесты на локальном и удалённом пути; мутация убита; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1 P2-2. crates/dacc-cli/src/gate/sequence.rs:97-104: с gate_command шаг тестов не идёт, и вердикт молчит о поле, хотя тексты обещают сверку."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта e0a9cfd и 287462b (в master — 388c5b8): вердикт называет пол несверенным; случай назван в README, GUARANTEES и l-cargo-config-residual; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-1. crates/dacc-cli/tests/loosening_cases/tests_floor_loosening.rs:8: новые дубли в тестах (функция toml, помощники toml_loosens и toml_tightens повторяют тела старых файлов)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта e0a9cfd (в master — 388c5b8): тесты debt_capacity и commit_test_profile переведены на общие помощники loosening_base; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-2. crates/dacc-cli/tests/gate_cases/gate_remote_tests.rs:392-393: удалённый тест случая «пол выполнен» проверяет только отсутствие «at floor» и пройдёт при отказе по другой причине."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта e0a9cfd (в master — 388c5b8): тест проверяет, что шаг тестов пройден; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-3. crates/dacc-cli/src/gate/cargo_steps.rs:37-46: флаг --success-output не закреплён, вывод прошедших тестов может раздуть число."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта e0a9cfd и 287462b (в master — 388c5b8): --success-output=never в закреплённых флагах и в тексте upgrade; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-4. Красный тест посадки a_runner_that_runs_nothing_is_refused_with_the_number_and_the_floor красен на родителе из-за отказа незнакомого ключа tests_floor, а не из-за зелёного шага с нулём тестов."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Решение: краснота на родителе — отказ незнакомого ключа; существо показывает проба floor-logs/red-parent.log: на родителе runner = \"true\" давал GATE OK с 0 тестов; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-5. doc/limitation/l-cargo-config-residual.rs:7: ограничение не называет запас пола, зависимость числа от платформы и gate_command."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 287462b (в master — 388c5b8): ограничение называет все три случая и защиту .cargo/config.toml по умолчанию; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N1. crates/dacc-cli/src/gate/cargo_steps.rs:34-36: комментарий к флагу называет случай immediate, а число раздувает final с final-status-level = \"all\"."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 56d43b9 (в master — 388c5b8): комментарии называют случай final; код и тесты не менялись.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2, замечание. crates/dacc-cli/src/gate.rs:89-93: описание шага тестов не называет gate_command среди исключений сверки пола."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 56d43b9 (в master — 388c5b8): описание называет ярус с профилем, ярус записей и gate_command.") },
        },
    ],
    authors: nonempty_str!["Claude Sonnet"],
    decided_at: dacc_core::date!(2026, 12, 23),
);
