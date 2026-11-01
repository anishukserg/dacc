use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-digest-reader",
    title: NonEmptyStr::new("Ревью ридера журналов cargo dacc digest: живой поток, границы эвристик, свёртка, контракт"),
    angle: NonEmptyStr::new(
        "Шесть вопросов по существу, каждый проверен живой пробой реальным cargo и rustc, а не фикстурой: (1) смешанный поток --message-format=json читается одним проходом и ни один слой не теряется; (2) границы эвристик названы, а не скрыты — искал случай, где эвристика молча теряет или искажает суть; (3) свёртка повторов не складывает различное и не раздувает повторы; (4) read-only и инварианты решения 71 — ридер не запускает процессов, не пишет, digest без source и suppressed невозможен; (5) контракт dacc-outcome/dacc-digest и коды выхода соответствуют u-1-1-0-digest-reader и README; (6) анти-вакуум — два зонда с возвратом и сверкой blob-хэша со снимком."
    ),
    work: crate::work::w_digest_reader,
    reviewer: Reviewer::Profile(crate::admission::a_qwen),
    reviewed: Reviewed::Commit(CommitSha::new("cc9f094fb7462e2618a4d00c0bc9035dc9ebb9ab")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Ложное DIGEST OK на CI-логе с префиксом времени: журнал, который держит E0308, отвечает вердиктом OK и кодом выхода 0, а всё прочитанное уходит в suppressed. Контракт называет CI-лог входом (README, AGENTS.md, u-1-1-0-digest-reader), префикс времени — обычная форма выгруженного журнала GitHub Actions."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Исправлено: digest_text::strip_time срезает префикс времени GitHub Actions до разбора строки. Тест a_ci_log_with_time_prefixes_names_its_errors (digest_command.rs) красен на коде снимка cc9f094 и зелёный сейчас. Живая проба: журнал настоящего cargo build с префиксом 2026-10-31T12:34:56.1234567Z на каждой строке — «DIGEST FAILED: 1 error», код 1 (на cc9f094 — «DIGEST OK», код 0). Независимое ревью v-digest-reader-fixes проверило префиксные копии трёх живых журналов: тот же digest вплоть до suppressed."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Тот же отказ на журнале rustc --error-format=json: строки-диагностики без cargo-обёртки reason не распознаются, и живая ошибка компиляции даёт DIGEST OK, RC=0. Общей причиной первых двух находок служит отсутствие охраны «не понял ничего»: вердикт считается только по распознанным структурам, поэтому нераспознанный журнал отвечает OK, а не отказом или явной пометкой."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Исправлено и усилено: непустой файл без единой распознанной структуры отвечает «DIGEST NOT UNDERSTOOD», код выхода 2, код отказа digest-not-understood. Охрана судит каждый файл каталога, а не их сумму: распознанный сосед не покрывает нераспознанный (an_unread_file_in_a_directory_is_never_folded_into_clean). Живая проба: rustc --error-format=json — код 2. Тест an_unrecognized_log_is_refused_not_read_as_clean красен на cc9f094. Чтобы охрана не отвергала чистую сборку, статусные строки cargo (Compiling, Finished … target(s) in, Running unittests …, Doc-tests) считаются структурой (a_clean_cargo_log_is_understood_not_refused); одна строка постороннего текста с таким словом охрану не обходит (one_status_looking_line_does_not_make_arbitrary_text_a_cargo_log)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Каскадная строка считается отдельной ошибкой и входит в счёт сводки: «error: could not compile … due to 2 previous errors» даёт DIGEST FAILED: 3 errors при двух корневых причинах, а «error: test failed, to rerun pass …» и «error: doctest failed …» дают «1 error, 1 failed test» на один упавший тест. В JSON ошибки без кода и спана (code null, file пуст, line 0) попадают в messages.errors и в errors: 1, поэтому машинный потребитель читает ошибку компиляции там, где её не было; решение 71 и upgrade-запись обещают корневые причины с каскадом счётчиком."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Исправлено: производные (could not compile, aborting due to, test failed, to rerun, doctest failed, N targets failed:, could not document, build-finished с success:false) не множат корневые причины. При корне в журнале они свёрнуты счётчиком (a_cascade_error_is_not_counted_as_an_error, a_cascade_compiler_message_is_not_an_error_in_json); без корня сами служат свидетельством провала (a_cascade_line_alone_still_fails_the_verdict, a_crashed_test_binary_is_not_read_as_clean). Первая версия исправления гасила их безусловно и давала «DIGEST OK» при упавшем по сигналу тестовом бинарнике — это найдено живой пробой cargo test со stack overflow и исправлено до приземления. Судьба производных решается на весь digest, а не на файл, поэтому stdout и stderr, сохранённые раздельно, не двоят каскад (stdout_and_stderr_saved_apart_do_not_double_count_the_cascade)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Упавший doctest теряет место паники и суть: digest назвал «failed src/lib.rs - add (line 3) — Test executable failed (exit status: 101).» без места, хотя журнал держит «thread 'main' panicked at src/lib.rs:5:1:» и «assertion left == right failed, left: 4, right: 5». Причина — Block::feed закрывает блок на первой пустой строке, как только detail непуст, а у doctest перед строкой паники стоит преамбула harness с пустыми строками. Для DACC это основная форма отказа калитки: пол атак — 92 adversarial doctest."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Исправлено: блок stdout упавшего теста закрывается только границей («---- », «failures:», «test result:») или концом журнала; пустые строки преамбулы harness doctest его не рвут, первое место паники сбрасывает преамбулу. Живая проба: cargo test --doc с assert_eq! — «failed src/lib.rs - add (line 1) at src/lib.rs:5:1 — assertion left == right failed left: 4 right: 5». Тест a_doctest_log_keeps_the_panic_place_after_the_harness_preamble красен на cc9f094. Дополнительно a_doctest_after_a_failed_unit_run_keeps_its_panic_place: в журнале cargo test --no-fail-fast список имён первого прогона глотал блоки следующего бинарника — теперь прогоны отделены сводкой. Из двух паник в одном тесте называется первая (причина, а не join().unwrap())."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "При rendered: null заголовок сообщения пуст: digest печатает «error[E0308] src/lib.rs:5 » без сути, хотя поле message.message её содержит и никогда не читается. На живом cargo rendered всегда есть, поэтому находка низкой серьёзности, но запас в одну строку возвращает суть там, где её потерял бы потребитель."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Исправлено: при отсутствующем, null или пустом rendered заголовок берётся из message.message (a_message_without_rendered_reads_its_message_field, красен на cc9f094). Независимое ревью проверило все три формы — «mismatched types» во всех. Заголовок с цветом ANSI в JSON-экранировании \\u001b теперь тоже читается словами (a_json_diagnostic_with_ansi_codes_reads_like_a_plain_one)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Смешанный поток читается одним проходом, оба слоя сохраняются: на живом cargo test --message-format=json названы упавший тест с местом src/lib.rs:16:9 и сутью с left/right, счёт passed 1 и ignored 1 взят из сводки test result:, source и suppressed названы, код выхода 1."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Проба: крейт в /tmp/digest-probe с падающим, проходящим и игнорируемым тестами; журнал 29 строк — 7 строк-объектов cargo и сырой libtest. Digest: «failed tests::boom at src/lib.rs:16:9 — assertion `left == right` failed: deliberate mismatch left: 4 right: 5», «passed 1, ignored 1, suppressed 9 of 29 lines in 1 file», «source: /tmp/digest-probe/test-mixed.log», «DIGEST FAILED: 1 error, 1 failed test», RC=1. Второй бинарник в том же журнале: сводки накапливаются (0 + 1 = passed 1), оба провала названы своими именами."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Свёртка не складывает различное и не раздувает повторы: две строки одного сообщения дают одну запись со счётчиком ×2, а E0308 в src/lib.rs:2 и E0277 в src/lib.rs:8 остаются двумя записями с разными кодами и спанами."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Проба живым cargo check --message-format=json на крейте с двумя разными ошибками: digest назвал обе — «error[E0308] src/lib.rs:2 mismatched types» и «error[E0277] src/lib.rs:8 cannot add `&str` to `usize`», две заметки-производные и build-finished ушли в «suppressed 3 of 5 lines». Ключ свёртки — код, файл, строка, столбец, заголовок (digest_parse.rs, Digest::fold): совпадение всех пяти даёт счётчик, различие хотя бы в одном — отдельную запись."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Названная граница «строка вывода теста, начинающаяся с error[» не дала ложного FAILED на живом зелёном прогоне: libtest вклеил вывод теста в строку «test …», test_line отверг состояние, счёт пришёл из сводки — вердикт DIGEST OK, RC=0 при зелёном cargo test."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Проба: тест печатает «error[E0308]: fake head printed by a passing test» при --nocapture --test-threads=1; cargo test RC=0, digest — «passed 1, ignored 0, suppressed 8 of 16 lines», «DIGEST OK (no errors; 1 passed)», RC=0. Граница объявлена в документации модуля и в upgrade-записи (тест, печатающий JSON, от сообщения cargo неотличим); отдельная строка error[ вне блока stdout появилась бы только при выводе, который libtest не склеивает, и этот случай документация называет."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Read-only и инварианты решения 71 подтверждены: ридер не запускает процессов и не пишет в дерево, работает вне git и без реестра, digest без source и точного числа свёрнутых строк не печатается ни в одном из прогонов."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "По коду: в digest.rs, digest_parse.rs и digest_json.rs нет ни Command::new, ни process, ни fs::write, File::create, OpenOptions, remove_file, create_dir — только fs::read и fs::read_dir (grep пуст). Интеграционный тест the_reader_writes_and_runs_nothing_and_needs_no_repository сверяет git status до и после и прогоняет команду вне репозитория. Все мои пробы читали журналы из /tmp; git status дерева до и после прохода — те же 15 файлов работы, ни одного сверх."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Контракт dacc-outcome/dacc-digest и коды выхода соответствуют u-1-1-0-digest-reader и README по составу полей; расхождение текста с поведением — в счёте каскадных строк (третья находка), не в схеме."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Живой --format json разобран и сверен с записью: внешняя форма — schema dacc-outcome, command digest, ok false, verdict REFUSED, code digest-failed, reason «the log names 1 error and 1 failed test», fix null, next null, changed [], data.digest; объект dacc-digest несёт ровно объявленные ключи — schema, ok, files, source, lines, errors, warnings, messages.errors[] и messages.warnings[] с code, file, line, column, head, count, failed_tests, failed[] с name, place, detail, passed, ignored, suppressed. Коды выхода 0/1/2 подтверждены тестом a_missing_path_and_bad_flags_are_refused_with_a_code и живыми прогонами. Обвязка: DISPATCHED = 28 включает digest, код digest-failed внесён в code.rs и code/all.rs с описанием, подсказка в hint.rs вида No (исправление в журнале, а не в вызове — род подсказки верный), в commands.rs команда read-only с Cost::Instant, строка AGENTS.md и emit.rs идентичны."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Анти-вакуум: тесты действительно ловят потерю сути — два зонда показали красные тесты, оба сняты, blob-хэш файла тождествен снимку."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Зонд А — убран self.summary_seen = true в Tests::result (проглатывание сводки): the_summary_after_the_name_list_is_not_swallowed упал с assertion left: 1, right: 7 — счёт вернулся к построчному вместо сводного. Зонд Б — место паники перестало записываться (self.place = place заменено на let _ = place): юнит-тест a_failing_test_log_folds_into_one_digest упал с left: \"\", right: \"src/lib.rs:9:5\", а интеграционный a_failing_test_log_names_the_test_and_the_panic_place потерял « at src/lib.rs:9:5» из вывода. Оба зонда сняты восстановлением из копии вне дерева; git hash-object файла после возврата — fa226b2b57efc3a8bf0c7ee7c21063d6ed774a78, тождествен blob снимка cc9f094; копии удалены, git status показывает те же 15 файлов работы."
                ),
            },
        },
    ],
    authors: nonempty_str!["Qwen"],
    decided_at: dacc_core::date!(2026, 10, 31),
);
