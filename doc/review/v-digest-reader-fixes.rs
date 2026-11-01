use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-digest-reader-fixes",
    title: NonEmptyStr::new("Независимое ревью исправлений ридера журналов digest: свёртка производных, охрана, блоки libtest"),
    angle: NonEmptyStr::new(
        "Девять кругов по снимкам f4ff771, 031bfaf, 8c9c16f, 9882736, cb4c090, 89d7a53, 01865bc, 0e796e7 и 396fd13. На каждом снимке повторены воспроизведения прежних находок, а все собранные журналы (около ста семидесяти) прогнаны бинарниками соседних снимков; каждый сменившийся вердикт разобран и сверен с кодом выхода cargo. Журналы живые, сняты настоящими cargo 1.98–1.99.1, rustc и clippy: ошибки компиляции, упавший build.rs, unit- и doctest-провалы под --no-fail-fast, SIGABRT, exit(1) в тесте, цель harness = false, kill -9 тестового бинарника, timeout всего cargo, обрезка head -n, две паники, --nocapture, -q, should_panic, compile_fail и no_run, зелёный workspace во всех формах, тест, печатающий «failures:» как YAML-ключ, два процесса cargo в одном журнале, тесты, запускающие дочерний cargo с наследуемым выводом (зелёный, красный и упавший по сигналу дочерний прогон). Формы журналов — 2>&1, только stdout, раздельно stdout/stderr, --message-format=json и json-diagnostic-rendered-ansi, JSON с экранированием \\uXXXX в значениях, ключах и путях, CARGO_TERM_COLOR=always с гиперссылками OSC 8, принудительный прогресс-бар, CRLF, префикс времени GitHub Actions и его варианты, шаг CI `cargo test && cargo clippy -- -D warnings` в цвете и без. Режим каталога и --format json проверены для каждого вердикта. suppressed пересчитан построчно. Анти-вакуум: по одной порче на копии каждого снимка (git archive) с отдельным CARGO_TARGET_DIR и touch изменённого файла, затем digest_command, digest_logs и digest_runs (--no-fail-fast) и юнит-тесты digest бинарника. Журналы и копии — в scratchpad ревьюера, дерево репозитория не тронуто."
    ),
    work: crate::work::w_digest_reader,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("396fd13c6fe41a6425db3ab85c0a3d4fe37490bc")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Ложное DIGEST OK при упавшем тесте: сводка «test result: FAILED. 1 passed; 1 failed» читалась только ради passed и ignored, и журнал без строк «test … FAILED» и без блоков (--nocapture --test-threads=1, -q --nocapture) давал DIGEST OK, rc=0."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 8c9c16f по 01865bc nocap1.stdout, nocap1-json.stdout, quiet-nocap.stdout и слитый nocap1.log дают «failed tests::b_fails», «DIGEST FAILED: 1 failed test», rc=1; цветной вариант — то же. Смешанный mixed-names.stdout — «failed tests::red_prints_a_report_then_fails», «failed more::c_fails_silently», «failed tests::b_fails», «DIGEST FAILED: 3 failed tests»."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Ложное DIGEST OK на упавшем build.rs в каноничной форме `cargo build --message-format=json > build.json`: {\"reason\":\"build-finished\",\"success\":false} не читалось."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 031bfaf по 01865bc: buildrs-json.stdout — «error[-] the build failed (build-finished success:false)», «DIGEST FAILED: 1 error», rc=1. При корне строка сворачивается: err-json.stdout — «DIGEST FAILED: 2 errors»."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Охрана «не понял ничего» не действовала в режиме каталога: нераспознанный файл (цветной лог ошибок, вывод rustc --error-format=json) рядом с распознанным давал DIGEST OK, rc=0."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 031bfaf по 01865bc: mixed2 (clean-build.log и rustc --error-format=json) — «DIGEST NOT UNDERSTOOD: mixed2/02-rustc.json holds no recognized structure», rc=2. Цветной журнал с 89d7a53 читается, поэтому mixed1 — «error[E0308] …», «error[E0277] …», «DIGEST FAILED: 2 errors», что верно по коду выхода сборки 101. Нечитанный файл при названном провале называется: «not understood: d-fail-readme/README.md», в JSON — unread == [\"d-fail-readme/README.md\"]."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Упавший по сигналу тестовый бинарник читался как чистый, если журнал — только stdout (в том числе --message-format=json) или цветной CARGO_TERM_COLOR=always: прогон «running N tests» без «test result:» не судился."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 031bfaf по 01865bc: crash-json.stdout, crash.stdout, crash-color.log и crash.log дают «error[-] a libtest run ended without a `test result:` summary (the test binary died, was killed or the log is cut)», «DIGEST FAILED: 1 error», rc=1. Живые обрывы — kill -9 тестового бинарника, timeout 3 cargo test, head -n — тоже FAILED."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Падение отдельной цели пропадало из digest: при --no-fail-fast SIGABRT в tests/crash.rs сворачивался, потому что в другой цели был упавший тест."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 031bfaf по 01865bc: mix.log — «error[-] a libtest run ended without a `test result:` summary …», «failed tests::unit_fails at src/lib.rs:5:9 …», «DIGEST FAILED: 1 error, 1 failed test», rc=1. Обратный порядок исправлен на 89d7a53, цель harness = false — на 01865bc; см. соответствующие находки."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "В режиме каталога производные снова считались ошибками: settle шёл на каждый файл, поэтому stderr без корня поднимал каскад при корне в stdout."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 031bfaf по 01865bc: split-build — «DIGEST FAILED: 2 errors» (было 3); split-test — «DIGEST FAILED: 2 failed tests» (было «3 errors, 2 failed tests»). Двойной счёт падения по сигналу в той же форме — отдельная находка."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Тест считался упавшим дважды, когда строка libtest несёт суффикс режима: « - should panic», а у doctest — « - compile fail» и « - compile» (no_run)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 8c9c16f по 01865bc: живой cargo test --doc с тремя doctest (compile_fail, no_run, should_panic) при сводке «0 passed; 3 failed» даёт «DIGEST FAILED: 3 failed tests»; target/gate/probe.log — «1 failed test» при сводке 1."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "suppressed не был точен: Block::feed при первой панике сбрасывал до трёх строк преамбулы, не считая их."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 031bfaf по 01865bc построчный пересчёт сходится: nff.log — «suppressed 18 of 58 lines», 40 непустых = 18 + 22; err-text.log 38 = 34 + 4; threads.log 16 = 8 + 8; clean-test.log 10 = 4 + 6; noplace.log 16 = 6 + 10. Точность закреплена юнит-тестом suppressed_counts_every_folded_line_of_a_doctest_block."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Файл из пустых строк давал DIGEST OK вопреки тексту README о непустом журнале."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Поведение прежнее (blank.log — «DIGEST OK», rc=0), но расхождение снято решением: README говорит «A log with no non-blank line is empty and reads as clean — a successful cargo build -q prints nothing». Граница: журнал только stdout от `cargo build > log` пуст и читается как чистый — это прямо названо в README."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Охрану обходила одна строка произвольного текста: «Running `./deploy.sh staging`» или «Compiling report v2 for Q3» засчитывались статусом cargo."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 031bfaf по 01865bc: script1.log, script2.log и script3.log дают «DIGEST NOT UNDERSTOOD: … holds no recognized structure», rc=2; настоящие статусы cargo распознаются, в том числе в цвете и с гиперссылкой OSC 8 (timings-links.log — «DIGEST OK (no errors; 0 passed)»)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Ложный FAILED на зелёном прогоне: строка «error: …», напечатанная тестом при --nocapture, судилась корневой ошибкой."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 9882736 по 01865bc: printer.log (cargo rc=0) — «DIGEST OK (no errors; 1 passed)»; тест, печатающий «error[E0001]: …», — «DIGEST OK (no errors; 1 passed)». Внутри прогона любой заголовок — вывод теста; граница названа в шапке digest_parse.rs и в README."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Покрытие сброса blocks_seen было вакуумным: каждый из двух сбросов страховал другого."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Начиная с 031bfaf сброс один — на «test result:». Порча, удаляющая его, краснит a_doctest_after_a_failed_unit_run_keeps_its_panic_place и юнит-тест the_summary_alone_ends_the_name_list_of_a_run."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Провал независимого процесса, писавшего в тот же журнал внутри окна прогона, прятался. На 031bfaf любая ошибка параллельной сборки давала DIGEST OK; 8c9c16f закрыл ошибки с кодом, 9882736 — итог «could not compile»."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С cb4c090 это сознательная граница, названная в шапке digest_parse.rs, в README («a foreign process writing into the same log during a run is not judged») и в upgrade-записи. Причина: внутри окна дочерний cargo, запущенный тестом с наследуемым выводом, и независимый процесс построчно неотличимы. Поведение совпадает с текстом: parallel3.log, parallel-lint.log, parallel-buildrs.log и parallel-doc.log на 01865bc дают «DIGEST OK (no errors; 1 passed)». Одним вызовом cargo граница не достигается: сборка в нём идёт до прогонов, ошибки doctest ложатся в блоки. Вне окна ошибки судятся: crash.log, затем err-text.log — «DIGEST FAILED: 3 errors»."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Зелёный `cargo test -- --nocapture` крейта с compile_fail doctest читался как FAILED (регрессия 8c9c16f): rustdoc печатает ожидаемую «error[E0308]» прямо в прогон."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 9882736 по 01865bc: doc-nocap.log (cargo rc=0) — «DIGEST OK (no errors; 3 passed)»; ws-nocap.log и цветной ws-color-nocap.log — «DIGEST OK (no errors; 7 passed)»."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Подпись «(not named in the log)» была ложна, когда журнал называл тест в сводном списке failures: без блоков (--nocapture)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 8c9c16f по 01865bc: nocap1.stdout — «failed tests::b_fails»; так же JSON-, CRLF-, цветная и GitHub-форма. При двух пробелах или табуляции после времени имя теряется, см. границу strip_time в записи о находках (а)–(д)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Любая строка «failures:» открывала список, и зелёный журнал получал ложные упавшие (регрессия 8c9c16f)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 9882736 по 01865bc: list-green-nocap.log, list-green-nocap1.log и CI-копия — «DIGEST OK (no errors; 1 passed)»; ci-yaml-step.log — «DIGEST OK (no errors; 0 passed)»; list-red.log — «DIGEST FAILED: 1 failed test» при сводке 1. Место паники теряется, когда тест печатает «failures:» в свой блок: эта граница названа в шапке digest_parse.rs."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Зелёный прогон читался как FAILED, когда тест запускает дочерний cargo с наследуемым выводом. «could not compile» дочернего судился, его «running N tests» засчитывался обрывом родителя, на cb4c090 дочернее «test failed, to rerun» закрывало окно родителя, а на 89d7a53 дочерний прогон, упавший по сигналу, оставлял глубину 2 и уводил сводку родителя во вложенные."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 01865bc (cargo rc=0 у всех): tool-bad.log — «DIGEST OK (no errors; 1 passed)»; tool-good.log — «DIGEST OK (no errors; 1 passed)»; tool.log — «DIGEST OK (no errors; 2 passed)»; tool2.log — «DIGEST OK (no errors; 2 passed)»; tool3.log (дочерний cargo test на фикстуре со стек-оверфлоу, затем дочерняя сборка с E0308) — «passed 2, ignored 0, suppressed 53 of 63 lines», «DIGEST OK (no errors; 2 passed)» (на 89d7a53 было «DIGEST FAILED: 1 error», «passed 0»). Порчи краснят: crash_follows → true — a_child_cargo_run_by_a_test_is_test_output_not_ours; без depth -= 1 в пропуске вложенного — a_child_cargo_that_crashes_inside_a_test_does_not_swallow_the_parents_summary."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Имена из списка failures: одного прогона занимали места упавших другого, «failures:» с отступом открывал список, а правила списка не были закреплены тестами."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С cb4c090 по 01865bc mixed-names.stdout называет верные имена (см. первую находку). Порчи краснят свои тесты: снятие отступа в четыре пробела — only_an_indented_line_is_a_name_in_the_failures_list; begin() без self.listed.clear() — a_failures_list_outside_a_run_does_not_leak_into_the_next_run; trimmed == \"failures:\" вместо колонки 0 — an_indented_failures_line_printed_by_a_test_opens_no_list."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "После бинарника, упавшего по сигналу, все следующие прогоны считались вложенными, хотя cargo сказал «test failed, to rerun» (регрессия cb4c090)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 89d7a53 по 01865bc: crash-first.log (SIGABRT в unit-бинарнике, затем упавший it_fails и упавший doctest; cargo rc=101) даёт «error[-] a libtest run ended without a `test result:` summary …», «failed it_fails at tests/it.rs:2:17 — … second binary failure …» и упавший doctest с местом. kill9.log — «failed it_fails at tests/it.rs:2:17 — … after the kill …», «DIGEST FAILED: 1 error, 1 failed test». exit-multi.log — «failed b_fails at tests/b_fail.rs:2:16 …» (на 396fd13 — «DIGEST FAILED: 3 errors, 1 failed test»). Журнал только stdout, где слова cargo нет, оставляет следующие прогоны вложенными. Это названо в шапке digest_parse.rs («после обрыва без слова cargo следующие прогоны выглядят вложенными, их подробности теряются, вердикт — нет») и совпадает с поведением: exit-multi.stdout — «DIGEST FAILED: 2 errors»."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "README обещал «ANSI colours are not stripped, so a coloured log is refused, not read», а цветной журнал с бесцветной частью libtest читался и давал DIGEST OK при живой ошибке."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 89d7a53 по 01865bc цвет срезается до разбора; README и шапка говорят, что ANSI и префикс времени срезаются. ci-color-clippy.log (`cargo test && cargo clippy -- -D warnings` с CARGO_TERM_COLOR=always, шаг rc=101) — «error[-] src/lib.rs:2 unneeded `return` statement», «DIGEST FAILED: 1 error». ci-color-steps.log, ci-color-steps2.log, err-color.log и hyperlinks.log (OSC 8) — FAILED с корнями. Чистые цветные — ws-color.log, ws-color-q.log, ws-color-nocap.log — «DIGEST OK (no errors; 7 passed)»."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Итог «could not document» не был признан производной, и провал cargo doc считался двумя ошибками при одном корне."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 89d7a53 по 01865bc: doc-alone.log (RUSTDOCFLAGS=\"-D warnings\" cargo doc, rc=101) — «error[-] src/lib.rs:1 unresolved link to `NoSuchItem`», «DIGEST FAILED: 1 error»."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Провал цели с harness = false сворачивался в счётчик, когда в журнале был другой корень."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "С 01865bc по 0e796e7 exit-multi.log (cargo test --no-fail-fast 2>&1: exit(1) в unit, SIGABRT во втором бинарнике, провал в третьем, c_custom с harness = false и exit(1); cargo rc=101) называет «error[-] process didn't exit successfully: `…` …» и «failed b_fails …». Провал c_custom назван отдельным корнем (на 89d7a53 его не было). На 0e796e7 этот корень спаривался с прогоном, который cargo уже оборвал своим словом; на 396fd13 это исправлено, см. соответствующую находку. Обычный провал с кодом 101 лишнего корня не получает: nff.log — «DIGEST FAILED: 2 failed tests», без ошибок. Заголовок обрезается squeeze до 157 символов, и на длинных путях имя бинарника и код выхода уходят за обрез. В журналах этого ревью путь длиннее 150 символов, на типичном пути CI (/home/runner/work/…) строка помещается. Порчи краснят: отключение ветки корня вне прогона — a_target_without_libtest_that_dies_is_named_next_to_another_root; без фильтра «process didn't exit successfully» в crash_detail — a_crash_tail_needs_caused_by_and_the_exit_line."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "При --message-format=json-diagnostic-rendered-ansi заголовок ошибки превращался в мусор: \\u001b сворачивался в «?»."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 01865bc json-ansi.stdout (живой cargo build --message-format=json-diagnostic-rendered-ansi с E0308/E0277) — «error[E0308] src/lib.rs:3 mismatched types», «error[E0277] src/lib.rs:9 cannot add `&str` to `usize`», «DIGEST FAILED: 2 errors» (на 89d7a53 было «?[1m?[91merror[E0308]?[0m…»). Экранирование \\uXXXX декодируется в значениях, ключах (\\u0072eason) и путях (src/модуль.rs). Обрыв посреди \\u даёт NOT UNDERSTOOD, а не панику. Суррогатная пара (😀 в форме ensure_ascii) даёт два U+FFFD — для заголовка это приемлемо: serde_json в cargo и rustc пишет не-ASCII сырыми байтами UTF-8, и та же строка без экранирования даёт «😀». Порчи краснят: \\u → «?» — a_json_diagnostic_with_ansi_codes_reads_like_a_plain_one и escapes_are_unwrapped_and_unicode_is_decoded; без strip_ansi в заголовке — a_json_diagnostic_with_ansi_codes_reads_like_a_plain_one."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "При принудительном прогресс-баре (CARGO_TERM_PROGRESS_WHEN=always) первая ошибка склеивалась с полосой через «\\r» и терялась."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 01865bc progress.log — «error[E0308] src/lib.rs:3 mismatched types», «error[E0277] src/lib.rs:9 …», «DIGEST FAILED: 2 errors» (на 89d7a53 — только E0277). CRLF-копии пяти журналов дают тот же digest, что исходные. Порча let last = raw в clean_line краснит a_progress_bar_repaint_does_not_hide_the_error_after_it."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "В режиме каталога со stdout и stderr, сохранёнными раздельно, мёртвый тестовый бинарник считался дважды (регрессия 01865bc): незакрытый прогон в stdout и «process didn't exit successfully» в stderr."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 0e796e7 settle парит «как умер» с оборванными прогонами на весь digest. split-crash (`cargo test > test.out 2> test.err`, стек-оверфлоу, cargo rc=101) — «error[-] process didn't exit successfully: `…`», «DIGEST FAILED: 1 error» (на 01865bc было 2). split-exit (--no-fail-fast; exit(1) в unit, SIGABRT во втором бинарнике, провал в третьем, c_custom с harness = false) — «DIGEST FAILED: 3 errors» (на 01865bc было 5): три мёртвых бинарника, по одному разу. Упавший тест третьего бинарника в этой форме не назван: после обрыва без слова cargo следующие прогоны stdout вложенные — граница названа в шапке digest_parse.rs. Один stderr-файл без stdout — «DIGEST FAILED: 1 error» и «3 errors», как на 01865bc. Если «как умер» и оборванный прогон принадлежат разным бинарникам (собранный из живых кусков каталог: stdout, обрезанный посреди прогона, плюс stderr со смертью цели harness = false), их спаривает счёт. Остаются «process didn't exit successfully» и «failed tests::boom», «DIGEST FAILED: 1 error, 1 failed test», а пропадает лишь пометка об обрезке журнала. Вердикт и оба настоящих провала сохранены, поэтому считаю это приемлемым: потери корня нет. Порчи краснят: без вычитания в unexplained — a_dead_binary_saved_as_stdout_and_stderr_is_one_error_not_two и every_dead_binary_of_split_streams_is_counted_once; без переноса crashes в errors — эти два и a_target_without_libtest_that_dies_is_named_next_to_another_root; без сложения unfinished в absorb — пять тестов; без сложения crashes в absorb — два. Порча, убирающая self.unfinished = 0, не краснит ни одного теста. Это не вакуум: settle по контракту вызывается один раз на digest (digest.rs:88), и повторного вызова в коде нет."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "В одном журнале 2>&1 смерть цели без libtest спаривалась с прогоном, который cargo уже оборвал своим словом, и один мёртвый бинарник пропадал из счёта (регрессия 0e796e7)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 396fd13 оборванные словом cargo прогоны считаются отдельно (cut) и с чужим «как умер» не парятся: unexplained = unfinished.saturating_sub(died) + cut. exit-multi.log (`cargo test --no-fail-fast 2>&1`, rc=101: exit(1) в unit, SIGABRT во втором бинарнике, провал в третьем, c_custom с harness = false) — «DIGEST FAILED: 3 errors, 1 failed test», как на 01865bc (на 0e796e7 было 2). Раздельная форма не изменилась: split-crash — «1 error», split-exit — «3 errors». Прочие формы тоже: crash.log и crash.err — «1 error»; cut30.log (сбой со словом cargo, затем обрезка) — «2 errors, 1 failed test»; tool3.log — «DIGEST OK (no errors; 2 passed)». Каталоги: exit-multi.log плюс обрезанный stdout — «3 errors, 2 failed tests»; crash.log плюс раздельный мёртвый бинарник — «2 errors» при двух мёртвых. Порчи краснят: cut, слитый обратно в unfinished, — in_one_stream_a_dead_target_does_not_cancel_a_run_cargo_already_cut; без + self.cut в settle и без self.cut += other.cut в absorb — по пять тестов. Порча, убирающая self.cut = 0, не краснит ни одного теста. Это не вакуум: settle вызывается один раз на digest (digest.rs:88)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Находки (а)–(д) ревью v-digest-reader остаются исправленными на 396fd13."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "(а) ci-err-text.log — «DIGEST FAILED: 2 errors»; ci-nff.log — «DIGEST FAILED: 2 failed tests»; CRLF-копии и копии с префиксом GitHub Actions (один пробел) дают тот же digest, что исходные. Граница: strip_time срезает ровно один пробел после времени (digest_text.rs). При двух пробелах или табуляции не опознаются строки JSON и «failures:» в колонке 0. GitHub Actions, docker logs -t и kubectl --timestamps ставят один пробел. (б) rustc --error-format=json (rustc-diag.json) — DIGEST NOT UNDERSTOOD, rc=2; цветной журнал с 89d7a53 читается. (в) err-text.log и rustc-text.log — «DIGEST FAILED: 2 errors»; nff.log — «DIGEST FAILED: 2 failed tests». (г) nff.log и doc.log — место doctest_bundle_2024.rs:6:1. (д) norender-*.json — «error[E0308] src/lib.rs:3 mismatched types». Две паники: threads.log — «failed tests::threads at src/lib.rs:6:13 — root cause in worker»."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Чистые журналы на 396fd13 не дают ложного FAILED и ложного NOT UNDERSTOOD; JSON-форма соответствует контракту."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Зелёный workspace (два крейта, unit с should_panic, интеграционный тест, бинарник, doctest с no_run и compile_fail): cargo test, -q, -- --nocapture и --message-format=json — «DIGEST OK (no errors; 7 passed)»; то же в цвете; --doc и --doc -- --nocapture — «3 passed»; --no-run, -- --list и cargo run — «DIGEST OK (no errors; 0 passed)»; все rc=0. tool.log, tool-bad.log, tool-good.log, tool2.log и tool3.log — DIGEST OK. Настоящие журналы шагов калитки DACC — attacks.log (170 passed), test.log (1613 passed), clippy.log, doc.log и прочие — DIGEST OK. JSON: OK — ok true, data.digest с unread []; FAILED — code digest-failed; NOT UNDERSTOOD — code digest-not-understood. Сверка 01865bc и 89d7a53 по 158 журналам: вердикт сменился только у exit-multi.log, json-ansi.stdout, progress.log и tool3.log, все в верную сторону. Сверка 0e796e7 и 01865bc по 168 журналам: сменились только split-crash и split-exit (верно) и exit-multi.log. Сверка 396fd13 и 0e796e7 по 171 журналу: сменился только exit-multi.log (2 → 3 errors, верно). На 396fd13 digest_command 14/14, digest_logs 17/17, digest_runs 20/20 и юнит-тесты digest бинарника 21/21 зелёные."
                ),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 1),
);
