use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-gate-diag",
    title: NonEmptyStr::new("Независимое ревью показа отказа шага калитки через digest ридера"),
    angle: NonEmptyStr::new(
        "Три круга: снимок e822327 (девять находок), снимок b588972 (две находки), снимок 0983a30 (родитель 27d8101); находки ниже — на 0983a30. Вывод 0983a30 на пробах прежних кругов сличён diff-ом с выводом b588972 и совпадает: паника build.rs, stack overflow в последней и не в последней цели, единичный упавший тест, ошибки компиляции, линты, workspace, Cargo.lock, cargo::error, fmt, атака, deny, команда проекта (скрипт и cargo test). Рабочее дерево совпадает со снимком по git hash-object каждого изменённого файла. Каждый вопрос — запуском настоящей калитки на пробных git-репозиториях из файлов minimal_crate_files. Бинарники снимков и бинарник 27d8101 (git archive, CARGO_TARGET_DIR в каталоге ревьюера) запускались на одних и тех же пробах, вывод сличён diff-ом. (1) Какие шаги получили --message-format=json и какие журналы остались текстом. (2) Все потребители журналов шагов: исходники, тесты, .github/workflows, .githooks, README, CONTRIBUTING, GUARANTEES, AGENTS, DACC.md, site, реестр через cargo dacc find. (3) Что видит человек при отказе против прежнего окна: E0425, E0308, E0382 и линт под -D warnings; линты clippy; workspace из двух членов; ошибка компиляции, паника и cargo::error в build.rs; падение теста и паника в потоке; stack overflow (SIGABRT) в последней и не в последней цели; единичный упавший тест; 200 различных ошибок; устаревший Cargo.lock; ошибка линковки с отсутствующей библиотекой; атака compile_fail с неверным кодом; cargo deny; fmt; команда проекта (скрипт, cargo test, cargo nextest, cargo clippy --message-format=json); cargo, убитый kill -9 посреди шага clippy. (4) Сводка COMMIT REFUSED у cargo dacc commit с хуками, с --log и без. (5) Размер журналов на полном workspace DACC. (6) Анти-вакуум: по одной порче на копии снимка, touch и целевые тесты (unit-тесты бинарника, gate_diag, gate, gate_attack_log, gate_export_lock, journal_gate, admission_bootstrap, landing_executor, gate_history_evidence, gate_landing_recheck, gate_landing_range, commit_rules, pre_commit, hook_verdict, output_contract). Дерево репозитория не тронуто, кроме этой записи."
    ),
    work: crate::work::w_gate_diag,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("0983a30c1b859f1e4ab43ea9ca1dca7d316a6a9a")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Ошибка компилятора без спана, чья причина лежит в самом сообщении rendered (строки «= note:»), теряет причину. Типичный случай — ошибка линковки с отсутствующей системной библиотекой. Проба: #[link(name = \"dacc_no_such_lib\")] и вызов из теста, падает шаг test. b588972 печатает «error[-] linking with `cc` failed: exit status: 1», затем «log tail outside the structured messages:» и в нём только «Compiling probe v0.1.0 (…)» и «error: could not compile `probe` (lib test) due to 1 previous error». Причины — «rust-lld: error: unable to find library -ldacc_no_such_lib» — в выводе нет, e822327 её тоже терял. 27d8101 печатал её хвостом окна вместе с «= note: some arguments are omitted…». Хвост берёт только строки вне JSON (digest.rs, context_lines пропускает каждую строку {\"reason\":), а у линковки вся причина внутри message.rendered строки compiler-message. Достижимо и полезно: ридер уже читает rendered (digest_json.rs:275-282). У ошибки без главного спана, пришедшей строкой compiler-message, блок контекста мог бы печатать остальные строки её rendered, а не только хвост вне JSON; набор полей digest это не меняет. Серьёзность средняя: недостающая системная библиотека — частый отказ шага test (находка круга b588972)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 0983a30 та же проба (шаг test) печатает после digest «errors without a span, as the compiler rendered them:», затем «error: linking with `cc` failed: exit status: 1», «  = note:  \"cc\" \"-m64\" …» (строка команды обрезана squeeze до 158 знаков с «…»), «= note: some arguments are omitted…», «  = note: rust-lld: error: unable to find library -ldacc_no_such_lib» и «collect2: error: ld returned 1 exit status», потом прежний хвост вне JSON. Сборочный скрипт с #[link(name = \"dacc_no_such_buildlib\")] в шаге clippy — то же: «rust-lld: error: unable to find library -ldacc_no_such_buildlib». Границы работают. Четыре упавшие линковки (lib test, tests/a, b и c): digest «… ×4», показаны ровно три rendered (RENDERED_MESSAGES), самая длинная строка вывода — 158 знаков, всего 30 строк. Три блока почти одинаковы — это повтор, а не потеря. Блок печатается только при непустом spanless_rendered: у паники build.rs и cargo::error (текст, не compiler-message) его нет, вывод совпадает с b588972. «aborting due to» в JSON rustc 1.99 не приходит, лишних блоков нет. Порчи на копии 0983a30: без проверки level «error» и без проверки пустоты спанов краснеет digest_json::tests::only_spanless_errors_give_their_rendered_text; RENDERED_LINES = 1 и RENDERED_MESSAGES = 0 краснят a_linker_error_keeps_the_note_that_names_the_missing_library."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Команда проекта, чей вывод — JSON cargo, теряет ошибку целиком: окно отбрасывает строки {\"reason\": (runner.rs, window_lines), а digest у шага project не показывается (shows_digest). gate_command = \"./check.sh\" с exec cargo clippy --locked --message-format=json -- -D warnings на библиотеке с E0308: b588972 печатает только «error: could not compile `probe` (lib) due to 1 previous error» ×2, «Checking probe …», full output и GATE FAIL. Ни кода, ни места, ни заголовка ошибки нет. e822327 печатал «error[E0308] src/lib.rs:5 mismatched types». 27d8101 печатал сырые строки JSON с rendered «error[E0308]: mismatched types --> src/lib.rs:5:5». Запись u-1-1-0-gate-diag говорит, что команда проекта не меняется, но для такой команды это неверно. Вывод фильтра JSON нужен только запасному окну структурного шага; для прочих шагов можно печатать rendered строк compiler-message вместо того, чтобы их выбрасывать. Серьёзность низкая: команда проекта с выводом JSON cargo встречается редко (скрипты, ищущие артефакты через cargo build или test --no-run --message-format=json) (находка круга b588972)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 0983a30 window_lines(text, structured) отбрасывает строки {\"reason\": только у структурных шагов, и show_failure передаёт structured = shows_digest(step). Та же команда проекта с cargo clippy --message-format=json: вывод 0983a30 и 27d8101 совпадает по diff — три строки JSON, в том числе с rendered «error[E0308]: mismatched types». Структурный шаг без digest остаётся без сырого JSON: kill -9 процесса cargo check во время clippy даёт «Compiling b …», «Checking a …», full output и «GATE FAIL: cargo clippy -D warnings (code 255)», хотя в журнале 3 строки JSON. Порчи на копии 0983a30: фильтр без structured краснит a_project_command_that_prints_cargo_json_shows_it_untouched и the_window_never_prints_raw_json_diagnostics; show_window(log, true) всегда — первый из них."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Корневая причина без спана (паника build.rs, бинарник теста, упавший по сигналу) скрывалась digest-ом, хотя окно 27d8101 показывало её хвостом (находка круга e822327)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 0983a30, как и на b588972, паника build.rs даёт «error[-] failed to run custom build command for `probe …`», затем «log tail outside the structured messages:» и в нём «thread 'main' … panicked at build.rs:2:5:» и «build script refuses: missing FOO_SDK». Stack overflow в последней цели: «thread 'overflows' … has overflowed its stack», «fatal runtime error: stack overflow, aborting», «error: test failed, to rerun pass `--test overflow`», строка «(signal: 6, SIGABRT…)», «error: 2 targets failed:». Тесты a_build_script_panic_keeps_its_cause_next_to_the_digest и a_test_binary_that_overflows_its_stack_keeps_its_cause. Граница — последние 12 строк. Если за упавшей целью идут другие (tests/overflow.rs, потом tests/zz_later.rs с 30 тестами), хвост заполняют «test later_22 … ok» … «test result: ok. 30 passed» и «error: 1 target failed: `--test overflow`»: строки «overflowed its stack» нет, как нет её и в окне 27d8101 на той же пробе. Имя цели видно. Не хуже базы, но ридер, видящий «Caused by: process didn't exit successfully … (signal: 6…)», мог бы нести эту строку в заголовке своей ошибки (digest_parse.rs:202-209)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Шаги атак показывали digest и теряли строку «Some expected error codes were not found» (находка круга e822327)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "STRUCTURED = clippy, test, doc, msrv-check, journal-check (runner.rs). Атаки, проба кодов, fmt, deny и команда проекта показываются окном. Атака compile_fail,E0080 на коде с E0308: вывод b588972 и 27d8101 совпадает по diff до времени прогона — «Some expected error codes were not found: [\"E0080\"]» дважды, «error: 1 target failed:» и «`--doc`». Тест a_failing_attack_keeps_the_line_naming_the_expected_code."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Сводка COMMIT REFUSED брала последние десять строк, и корень длинного digest выпадал (находка круга e822327)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 0983a30, как и на b588972, cargo dacc commit --log на пробе с 200 ошибками печатает в терминал «error[E0425] src/lib.rs:4 cannot find type `Missing` in this scope ×2» первой строкой, за ней восемь E0308 со строк 10…45 и GATE FAIL. Квота: digest_take = min(digest, 10 − min(3, others)) — у последних строк калитки всегда остаётся место, и GATE FAIL не теряется. Порядок вывода сохранён сортировкой индексов, дубликатов нет. Без строк digest (отказ fmt) сводка совпадает с 27d8101 по diff. Четыре ошибки — те же строки, что на e822327. Падение тестов с бинарником, упавшим по сигналу: три строки digest и «fatal runtime error: stack overflow, aborting», «error: test failed, to rerun pass `--test overflow`», «error: 2 targets failed:», GATE FAIL. Тест the_root_of_a_long_digest_is_not_pushed_out_of_the_evidence."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Команда проекта шла через digest и теряла свои строки с отступом, а nextest — место паники (находка круга e822327)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 0983a30, как и на b588972, вывод скрипта с «error: integration suite failed», «  database: connection refused at 127.0.0.1:5432» и «  hint: …» совпадает с 27d8101 по diff. cargo test как команда проекта — тоже совпадает. cargo nextest run отличается только собственными недетерминированными строками nextest: порядком (1/2) и (2/2) и «1 test still running». Есть место паники «panicked at src/lib.rs:12:9:» и «FAIL … probe tests::red». Тест a_failing_project_command_keeps_its_own_lines. Команда с выводом JSON cargo — отдельная находка."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Комментарий кода утверждал, что журнал cargo deny останется окном, а он шёл через digest (находка круга e822327)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 0983a30, как и на b588972, вывод gate --full на пробе с license = \"GPL-3.0-only\" совпадает с 27d8101 по diff: «error[rejected]: failed to satisfy license requirements», предупреждения и «advisories ok, bans ok, licenses FAILED, sources ok». Комментарий shows_digest (runner.rs) теперь верен. Отдельного теста на deny нет — его шаг требует cargo-deny и базы, но порча (з) краснеет на атаках и команде проекта, а deny идёт тем же путём."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Ложная корневая ошибка «error[-] 1 target failed:» (находка круга e822327)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "digest_text.rs, cargo_summary: «N target failed:» в единственном числе — тоже производная. На 0983a30, как и на b588972, один упавший unit-тест даёт «failed tests::red at src/lib.rs:12:9 — assertion `left == right` failed left: 1 right: 2» без строки «target failed». Тесты cascade_and_summary_heads_are_derivative и a_failing_test_step_names_the_test_and_its_panic_place."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Запасное окно на JSON-журнале печатало сырые строки JSON (находка круга e822327)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Живое воспроизведение на b588972 и повтор на 0983a30: build.rs второго члена спит 20 с, во время шага clippy — kill -9 процесса cargo check. Вывод: «Compiling b v0.1.0 (…)», «Checking a v0.1.0 (…)», full output и «GATE FAIL: cargo clippy -D warnings (code 255)», ни одной строки {\"reason\": (в журнале их 3). Тест the_window_never_prints_raw_json_diagnostics."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Непокрытое поведение: journal-check без JSON, пустой digest, окно пробы (находка круга e822327). Анти-вакуум на копии b588972."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Все девять порч краснят. Блок контекста всегда: a_failing_clippy_step…, a_failing_test_step… и a_failing_doc_step…. Блок контекста никогда: a_build_script_panic_keeps_its_cause… и a_test_binary_that_overflows…. STRUCTURED с attacks: only_the_json_steps_show_a_digest и a_failing_attack_keeps_the_line…. STRUCTURED с project: only_the_json_steps… и a_failing_project_command_keeps_its_own_lines. journal-check без JSON: the_journal_check_step_writes_a_structural_log_and_shows_its_digest. digest_take = 0: the_root_of_a_long_digest_is_not_pushed_out_of_the_evidence. Без «target failed:» в единственном числе: cascade_and_summary_heads_are_derivative и a_failing_test_step_names…. Без фильтра {\"reason\": в окне: the_window_never_prints_raw_json_diagnostics. show_failure без shows_digest: a_failing_project_command… и a_failing_attack…. Пустой digest без ошибок и упавших покрыт a_log_with_nothing_to_say_gives_no_digest. Проверка understood убрана как мёртвая — это эквивалентная порча (в) первого круга. Окно пробы идёт через show_failure(\"probe\" | \"msrv-probe\") и STRUCTURED, которые закреплены only_the_json_steps_show_a_digest."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Исход работы обещал «rendered каждой различной ошибки», а калитка печатает заголовок; автор переписал исход (находка круга e822327)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Правка исхода — не подгонка, а выравнивание по уже приземлённому и отревьюенному контракту ридера. Ридер печатает заголовок (первую строку rendered), и решение 71 запрещает менять набор полей digest без отдельного решения. Прежнее окно тоже показывало только строки заголовков, а новый текст прямо называет, что показано: заголовок, хвост у корня без спана, окно у атак, пробы, fmt, deny и команды проекта. Ошибки со спаном код и место называют, их rendered — сниппет и help — в отказе нужен меньше. Rendered нужен там, где у ошибки нет спана, а причина живёт в его строках «= note:» (линковка). Этот остаток был записан находкой круга b588972 и закрыт в 0983a30: у ошибки без спана калитка печатает её rendered целиком (до трёх сообщений по 14 строк)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Блок контекста не шумит на обычных отказах; где он есть, он ограничен и может повторять строки digest."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 0983a30, как и на b588972, у ошибок со спаном блока нет: E0425, E0308, E0382 и линт под -D warnings, линты clippy, workspace из двух членов, единичный упавший тест — вывод совпадает с e822327. Блок появляется только у корня без спана и не длиннее 12 строк. Устаревший Cargo.lock: блок возвращает «help: to generate the lock file without accessing the network, remove the --locked flag and use --offline instead.», которую терял e822327. cargo::error из build.rs (форма doc/build.rs): блок повторяет «error: probe@0.1.0: dacc: journal event 12: …» и «error: failed to run custom build command …» сырыми строками под их строками digest и добавляет «Compiling probe …». Это повтор, а не потеря. У линковки хвост из одного шума («Compiling», «could not compile»), но причину на 0983a30 несёт блок rendered над ним."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Набор шагов с JSON и текстовые журналы соответствуют заявлению; потребители журналов шагов не читают JSON вместо текста."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "sequence.rs между e822327 и 0983a30 не менялся: JSON у clippy, test, doc, msrv-check и journal-check, у прочих шагов его нет. gate --full на пробе: clippy.log, test.log, doc.log и msrv-check.log содержат строки {\"reason\":…}; attacks.log, msrv-attacks.log, probe.log, msrv-probe.log, deny.log и fmt.log — ни одной. gate --journal-only: в journal-check.log 3 строки JSON, отказ — «error[E0308] src/lib.rs:2 mismatched types». Из кода журналы читают только attacks.rs:43 (attacks.log, msrv-attacks.log) и probe.rs (probe.log) — все текстовые. pre_push.rs читает свой журнал deny. Хуки и cause::from_output читают только строку GATE FAIL. CI, .githooks и документы журналов шагов не читают. Счёт атак не сломан: gate --full на пробе доходит до шага deny, пройдя attacks и msrv-attacks."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Ошибки компиляции и упавшие тесты показаны лучше прежнего окна."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 0983a30, как и на b588972: «error[E0425] src/lib.rs:10 cannot find value `undefined_thing` in this scope ×2», «error[clippy::needless_return] src/lib.rs:5 …», «error[E0425] b/src/lib.rs:5 …», «failed tests::boom at src/lib.rs:22:9 — assertion `left == right` failed left: 4 right: 5», «failed tests::thread_panics at src/lib.rs:27:31 — inside a worker thread». 27d8101 давал заголовки без спанов, четыре строки «could not compile» и «test … FAILED» без места. ×2 при --all-targets — два сообщения cargo для lib и lib test: в JSON cargo их не сливает. Счёт честный. 200 различных ошибок показаны все, корнем первым. fmt (Diff in и манифест с несуществующей path-зависимостью) совпадает с 27d8101 по diff."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Размер журналов JSON проблемы на диске и в CI не создаёт."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Замер на полном workspace DACC (копия e822327; флаги шагов в 0983a30 те же), пути приведены к /home/dev/dacc. clippy: 148–150 КБ JSON против 72–224 байт текста. doc: 32–34 КБ против 0,15–2,3 КБ. journal-check: 18,6 КБ против 72–142 байт. msrv-check — как cargo check: 150 КБ. test: 146 КБ текста плюс около 130 КБ строк compiler-artifact. Итого около 0,6 МБ на прогон против 0,17 МБ. Журналы перезаписываются каждым прогоном, CI их не выгружает."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Сборка, форма и тесты снимка 0983a30."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "cargo build --locked -p dacc-cli в /home/dev/dacc собирается. На копии 0983a30 cargo fmt --all --check чист, cargo clippy --workspace --all-targets --locked -- -D warnings — код 0. cargo test --workspace --all-targets --locked --no-fail-fast: 184 блока, 1674 прошли и 2 красных — всего 1676, как у автора (на b588972 было 1673). Оба красных от среды копии. status_command::a_claim_of_another_worktree_names_its_owner — длинный путь каталога ревьюера обрезается «…». roadmap::tests::roadmap_renders_the_plan — копия git archive без .git даёт «Built from an unknown commit». Оба красны и на копии e822327. cargo dacc rules — RULES OK, cargo dacc status — stale: none."
                ),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 1),
);
