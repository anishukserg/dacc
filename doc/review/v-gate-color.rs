use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-gate-color",
    title: NonEmptyStr::new("Первый круг по b696b1c: CARGO_TERM_COLOR=never в build_env и в удалённом скрипте снимает дефект шага атак; тест красноты красный на 1977ebb по дефекту; три находки P3 о текстах"),
    angle: NonEmptyStr::new("Прочитан дифф 1977ebb..b696b1c против исхода doc/work/w-gate-color.rs и решений дирижёра 1-6. Сверены все запуски калитки: cargo_command (runner.rs:16) идёт к fmt, clippy, test, doc, атакам, msrv и атакам msrv, deny, сборке, пробе кодов; extra_command (extra.rs:76) — к добавочным шагам, версиям их закрепления и ночному ярусу; local_versions (remote.rs:313); удалённый inner() задаёт never после env-файла машины и чистки opts; вне калитки cargo_command получают red_detect.rs:57, push_check/deny.rs:43 и внешняя калитка хука hooks.rs:373. gate_command (sequence.rs:292) окружения сборки не получает, его журнал читает только digest. Переменная CARGO_TERM_COLOR старше [term] color конфигурации cargo, nextest берёт её же для --color; --color в командах шагов нет; NEXTEST_* снимаются локально и на машине. Краснота: worktree на 1977ebb с одним тестом из b696b1c — a_step_does_not_inherit_the_color_of_the_user_environment красный на gate_extra_steps_closing.rs:79 с GATE FAIL attacks log is inconsistent: line 5 is outside any Doc-tests block, то есть по дефекту, а не по сборке. На b696b1c зелёные 4: тест красноты, a_step_runs_with_the_build_environment_of_the_gate, the_run_on_the_machine_has_no_color_even_when_the_env_file_asks_for_it, a_colored_log_is_still_read_by_the_digest. Переписанный тест цвета держит обещание сквозь калитку: журнал шага цветной (assert ESC), digest называет провал и место. Временный каталог модульного теста — по образцу соседних (temp_dir + pid), уборка до assert. Upgrade None обоснован: Recommended в UpgradeAction нет, проекту делать нечего. Не проверено: полный шаг тестов калитки, живая тестовая машина, обходы с умыслом (алиас nextest в конфигурации cargo, cargo-обёртка в PATH env-файла, --config term.color в RUSTFLAGS-подобных путях)."),
    work: crate::work::w_gate_color,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("b696b1ceb76d8371cfd96ee0682238aacb8e8718")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P3] Док-комментарий inner() говорит обратное задуманному. crates/dacc-cli/src/gate/remote_script.rs:93-95: «Окружение сборки (…) задано после файла машины: его значение не перекрывает файл.» Именительный и винительный у «значение» и «файл» совпадают, и прямой порядок читается как «значение окружения сборки не перекрывает файл машины», то есть файл главнее, — а код (remote_script.rs:107 после . \"$env_file\" на :103) и тест :230 держат обратное. Исправить: «файл машины его не перекрывает» или «оно перекрывает значение из файла»."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[P3] Тексты для пользователя обещают never шире, чем код. doc/upgrade/u-1-2-0-gate-color.rs:8 «to every process of its steps» и CHANGELOG.md:78 «to all its steps», но команда проекта gate_command (crates/dacc-cli/src/gate/sequence.rs:292) идёт через tree_command без build_env и цвет пользователя наследует; отказа это не даёт (журнал читает только digest, который срезает ANSI), но проект с gate_command и always увидит цветной журнал project вопреки записи. Обратно, how той же записи «The color of cargo outside the gate (cargo build, cargo dacc run) is not touched» не упоминает, что never теперь получают и cargo test проверки красноты work land --red-before (crates/dacc-cli/src/red_detect.rs:57) и cargo deny проверки push (crates/dacc-cli/src/push_check/deny.rs:43). Исправить: в subject и CHANGELOG назвать gate_command исключением (или осознанно дать ему build_env либо только цвет), в how назвать --red-before и проверку push."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[P3] Док-комментарий extra_command устарел: crates/dacc-cli/src/gate/extra.rs:74-76 перечисляет окружение шага как «каталог сборки дерева и RUSTUP_AUTO_INSTALL=0», а build_env (runner.rs:28-33) теперь даёт и CARGO_TERM_COLOR=never; README крейта (README.md:77-78) уже называет все три. Исправить: дописать never или сослаться на build_env вместо перечня."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 16),
);
