use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-nightly-quality",
    title: NonEmptyStr::new("Первый круг по a56b78f и d708d82: две средние находки (тайм-аут шарда мутантов ниже того, что даёт замер калитки под той же нагрузкой; счёт упавших под инструментированием видит только FAIL и пропускает тесты, убитые сигналом или тайм-аутом) и пять низких"),
    angle: NonEmptyStr::new("git diff 695b3f7 d708d82 без doc/work (8 файлов) против исхода doc/work/w-nightly-quality.rs:11 и решений дирижёра /tmp/dacc-agent/1.2/nightly-decisions.md. Читаны tools/nightly/mutants, tools/nightly/coverage, crates/dacc-cli/tests/nightly_wrappers.rs, потребитель шагов crates/dacc-cli/src/gate/extra.rs (extra_versions, extra_command, version_command, render), gate/runner.rs (build_env, tree_command), gate/timed.rs (группа процессов, тайм-аут), правки CHANGELOG.md, GUARANTEES.md:233, doc/limitation/l-no-server-check.rs:10, crates/dacc-cli/README.md:89-130, dacc.toml:41-60. Сверены журналы автора: /tmp/dacc-agent/1.2/cov-probe/run.log (56 строк FAIL, после sort -u 28 — совпадает с Summary nextest, дубли итоговой сводки снимаются верно), /tmp/dacc-agent/1.2/gate-nightly.log (cargo dacc gate --nightly прошла оба шага, шард 0/4000: мутант dacc-cli 4 с сборки + 454 с тестов, базовый прогон 508 с, load average 42-47 по gate-load-start/end). Короткая проба обёртки мутантов с поддельным cargo: n=00 — деление на ноль, выход 1; n=08 — ошибка основания, выход 1; n=010 — шард считается по модулю 8, а cargo-mutants получает 1/010. Полный прогон покрытия и шард мутантов не запускались; исходник cargo-llvm-cov 0.9.1 (поведение --ignore-run-fail при ошибке сборки) не читан — его нет в реестре cargo машины."),
    work: crate::work::w_nightly_quality,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("d708d82fe07dbbea85ed09d1a2f73cbfa64c1f77")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[средняя] Тайм-аут шарда мутантов ниже того, что даёт собственный прогон калитки. dacc.toml:59 (step_mutants_timeout = \"21600\") и crates/dacc-cli/README.md:118-122 опираются на 251 с на мутант dacc-cli при load average 22-30 и называют 3,7 ч оценкой. Прогон cargo dacc gate --nightly (/tmp/dacc-agent/1.2/gate-nightly.log) при load average 42-47 — той же нагрузке, по которой назначен тайм-аут cov, — дал 458 с на мутант dacc-cli (4 с сборки + 454 с тестов) и 508 с базового прогона. Шард из 130: около 48 мутантов dacc-cli (68% от 9218 / 130) × 458 с + 508 с ≈ 22 600 с, больше 21 600 с. Мутант с бесконечным циклом ест ещё до 2200 с (авто-тайм-аут cargo-mutants в том же журнале). Тайм-аут шага — провал: ночь без чисел и без шарда, шард вернётся через 130 дней. Исправить: n или тайм-аут по замеру под нагрузкой 42-47 с запасом (например n = 260 или тайм-аут 12 ч) и назвать в README замер прогона калитки, а не оценку при меньшей нагрузке."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[средняя] Счёт упавших под инструментированием видит только статус FAIL. tools/nightly/coverage:47 берёт строки '^[[:space:]]+FAIL \\['. Тест, убитый сигналом или тайм-аутом, nextest печатает как SIGSEGV, SIGABRT, SIGKILL, TIMEOUT или LEAK-FAIL; такой тест в Summary считается упавшим, но в список и в последнюю строку не попадает. При --ignore-run-fail (coverage:40) шаг проходит. Под инструментированием переполнение стека — SIGABRT — вероятнее обычного. Получается, что настоящее падение не названо, хотя README:108 обещает: «the step names each failed test». Исправить: брать число упавших из строки Summary nextest («N failed», плюс «timed out», если есть) и сверять со списком. В список брать все неуспешные статусы: FAIL, TIMEOUT, SIG*, ABORT, LEAK-FAIL. Тест с поддельной строкой SIGABRT и TIMEOUT в nightly_wrappers.rs:55."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] При тайм-ауте шага cov его журнал пуст. tools/nightly/coverage:40-42 копит вывод cargo llvm-cov nextest во временном файле и печатает его только после выхода. Калитка по тайм-ауту убивает группу (crates/dacc-cli/src/gate/timed.rs, terminate), и тогда в extra-cov.log нет ни строки — как раз там, где нужна диагностика. Временный файл в TMPDIR после SIGKILL остаётся. Исправить: писать в журнал и одновременно в stdout. Например, вывести код через файл: { cargo …; echo $? >\"$log.code\"; } 2>&1 | tee \"$log\". Или ловить TERM в trap и печатать журнал до выхода."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Удаление чужого профиля не ограничено каталогом сборки. tools/nightly/coverage:61-64 удаляет любой путь из строки «warning: <путь>.profraw: raw profile version mismatch», проверяется только суффикс .profraw. Путь может быть абсолютным, вне $CARGO_TARGET_DIR/llvm-cov-target, с ..; пробелы обрабатываются верно (IFS= read -r). Тест nightly_wrappers.rs:375-380 сам закрепляет удаление файла вне любого каталога сборки (stray.profraw в каталоге сценария). Источник путей — llvm-profdata над профилями, которые собрал cargo-llvm-cov, так что риск невелик. Но обещание «только свои .profraw» кодом не держится. Исправить: удалять, только если путь начинается с \"${CARGO_TARGET_DIR}/llvm-cov-target/\" и не содержит /../. Иначе — отказ шага с именем файла. Добавить тест, где путь вне каталога остаётся."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] n с ведущим нулём. tools/nightly/mutants:26 отсекает только литерал 0, а :32 считает k в арифметике оболочки, где 010 — восьмеричное 8. Проба: n=010 даёт шард по модулю 8 при --shard k/010, и cargo-mutants читает 10 — шарды 8 и 9 никогда не идут. n=00 даёт деление на ноль, n=08 — ошибку основания; оба выходят с 1 без строки usage. Текущее 130 не задето. Исправить: отказывать n и k с ведущим нулём (шаблон 0*), или нормализовать их через $((10#…)), но это не POSIX, или через expr. Добавить «00», «010» в bad_shard_arguments_are_refused_before_cargo_runs (nightly_wrappers.rs:225). Заодно: date +%s не входит в POSIX, хотя есть в GNU, BSD и busybox; стоит назвать это в комментарии обёртки."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Каталог результата мутантов по умолчанию общий и предсказуемый. tools/nightly/mutants:44 — ${TMPDIR:-/tmp}/dacc-nightly. Два дерева или клона, идущие ночным ярусом одновременно, пишут в один mutants.out: cargo-mutants переименует чужой результат в .old или откажет по lock.json. На машине с несколькими пользователями каталог в /tmp может заранее создать другой пользователь. Исправить: брать каталог от каталога сборки калитки до unset (out=${DACC_NIGHTLY_OUT:-$CARGO_TARGET_DIR/nightly}) — там не идут сборки, только mutants.out. Либо назвать ограничение в README."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Смысл шагов вынесен из-под ручки ослабления. Команда шага в dacc.toml (step_mutants_command = \"tools/nightly/mutants 130\") и её версия закреплены. Ослабление ловят loosening/extra_steps.rs и будущая защита w-rules-protection (doc/work/w-rules-protection.rs:11 — только ключи dacc.toml). Но разбор кодов выхода (tools/nightly/mutants:53-59), --ignore-run-fail и счёт упавших (tools/nightly/coverage:40,47) живут в обёртках, и их правка не считается ослаблением. Например, `0 | 2 | 3)` → `*)` в mutants пройдёт без Dacc-Loosen. Сверка версии через обёртку закрепление не ослабляет: --version и запуск идут через тот же cargo в том же PATH и каталоге, а снятый CARGO_TARGET_DIR на выбор бинаря не влияет. Но честность ответа держит только ревью обёртки. Исправить: внести tools/nightly/ в защищаемые пути w-rules-protection или назвать это в README рядом с перечнем ослаблений (README:86-88)."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 15),
);
