use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-gate-tree-isolation",
    title: NonEmptyStr::new("Независимое ревью раздельных каталогов сборки рабочего дерева и дерева коммита"),
    angle: NonEmptyStr::new(
        "Снимок e48bc9c. Чтение диффа gate.rs, layout.rs, args.rs и build_lock.rs и теста gate_tree.rs; сквозная проверка настоящего случая на самом репозитории: cargo dacc gate --full на рабочем дереве с новым кодом, затем коммит этой записи настоящим хуком pre-commit при старом HEAD. Порчи автора и полный прогон workspace ревьюер не повторял."
    ),
    work: crate::work::w_gate_tree_isolation,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("e48bc9c5c86fb980703a04802a23c41f56fd44a3")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Дефект настоящий и в опасную сторону: коммит с падающим тестом после зелёного прогона рабочего дерева получал GATE OK."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Тест the_commit_tree_gate_fails_a_broken_test_after_a_green_working_tree_run красный на родителе по отчёту автора и зелёный на снимке. Ложный отказ в формулировке постановки не воспроизвёлся, что честно названо; воспроизведён вариант с красным тестом в рабочем дереве."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Сквозная проверка настоящего случая, которого тесты не покрывают: они подражают выгрузке хука копией."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Та же последовательность, что упала 2026-11-02 на двадцати тестах: cargo dacc gate --full на рабочем дереве собрал в target/gate-tree, target/gate прогон не тронул, а коммит этой записи настоящим хуком прошёл без очистки артефактов."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Выбор каталога: рабочее дерево определяется сравнением канонических путей, явный --build главнее, дерево хука и дерево приземления на прежних местах."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "gate.rs: working равно истине только при root == tree после canonicalize, поэтому явно названный корень — тоже рабочее дерево, и это верно: дерево то же. Выгрузка хука лежит в другом пути и остаётся в target/gate. Производные шагов получают суффикс поверх основного, замок у каждого каталога свой. Шапка gate.rs, args.rs и build_lock.rs описывают новое положение; журналы в src никто из target/gate для рабочего дерева не читает."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Цена: новый каталог занимает диск и один раз собирается заново."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Названо в upgrade. Каталог появляется только у того, кто запускает калитку на рабочем дереве вручную; хуки и приземление им не пользуются. Сознательная цена за честный вердикт."
                ),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 2),
);
