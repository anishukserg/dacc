use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-gate-dupes",
    title: NonEmptyStr::new("Два круга по заходам A (4fdac3f, e4cdd42, правка afcebfb) и B (e4cdd42..47789e4, правка 4cfb80a): адаптер cargo-dupes и сведение копий верны, файлы настройки cargo-dupes защищены, вердикты и тексты CLI прежние, находки закрыты"),
    angle: NonEmptyStr::new("Заход A, круг 1 по 4fdac3f и e4cdd42 (родитель 7e70ed4): НЕ ГОДНО, одна P1, две P2, пять P3 (review-dupes-a). Проверено. (1) Фильтр адаптера сверен с исходом: точные группы — второй документ, комментарии снимает strip_comments (record_text.rs:184), сигнатура режется по первой `{` (все 588 членов начинаются со строки кода), порог пяти непустых строк с тестом границы 4/5, подгруппа — равный текст и не меньше двух членов. (2) Нечитаемый файл и line_end вне файла — отказ, start == 0 и start > end — отказ; форма вывода: текст без `--format json` и подкоманда `stats` отказаны, чужая версия — закреплением step_dupes_version; на машине без cargo-dupes отказ сверки версии до запуска шагов (gate/extra.rs:41-62). (3) stderr: у шага с базой run_timed_split пишет в журнал один stderr (timed.rs:69-91), второго запуска нет. (4) Ручки: смена адаптера — ручка (loosening/extra_steps.rs:109-115), ввод — свободно; команда, ярус, тайм-аут, версия и база — ручки. Пропуск был один: файлы dupes.toml и .dupes-ignore.toml (P1-1), проба на фикстуре дала ноль групп вместо одной. (5) Три мои мутации красные: подгруппа без сверки текста, ветка adapter changed выключена, сигнатура не отрезается; пять мутаций исполнителя по логам красные. (6) Патч владельца: git apply --check OK, порядок cov, mutants, transitive сохранён, имя dupes_report разбирается (config/extra.rs:162). (7) dupes.txt пересчитан независимо по выводу cargo dupes и скрипту разведки: 58 ключей совпали на e4cdd42. Заход B, круг 1 по e4cdd42..47789e4 (9 коммитов): ГОДНО С ЗАМЕЧАНИЯМИ, одна P2 и шесть P3 (review-dupes-b). Проверено. (1) Kind и is_package_name: одно определение (dacc-scan/src/workspace_ext.rs:46), порядок вариантов Normal<Build<Dev сохранён, тесты Kind на месте (workspace_deps_tests.rs:5-21, :65), emit all --check fresh, rules OK. (2) Вход правил: три разбора идут через record::entry_form, проба на 12 формах против e4cdd42 нашла расхождения P2-1 и P3-1; ручка ослабления (loosening.rs:349) совпадает со старой на всех 12 формах; две мутации (калитка принимает путь, Exempt не распознаётся) краснеют на тесте согласия и тестах ручек. (3) journal.toml#: три прежние копии побайтно одинаковы, края 0, без номера, чужой файл, хвост `#3x` совпадают. (4) read_dir и Dacc-Work перенесены без изменений, тест текста трейлера есть. Круг 2 по afcebfb и 4cfb80a (review-dupes-r2): ГОДНО С ЗАМЕЧАНИЯМИ, все находки круга 1 закрыты, новая одна P3 (CHANGELOG), закрыта 5ee0488. Проверено. A P1-1: оба файла в DEFAULT_FILES (loosening/quality.rs:37-44), юнит и интеграционные тесты quality_files_loosening.rs, мутация без .dupes-ignore.toml даёт 3 красных, коммит .dupes-ignore.toml без Dacc-Loosen отказан с loosening-unstated; другие входы cargo-dupes 0.2.1 сверены по исходнику (config.rs:120-140, ignore.rs:9,34), переменных окружения нет. A P2-1: отказ на trim и starts_with Warning: (baseline_dupes.rs:57-61), мутация только Failed to parse красная; на настоящем дереве код 0 и пустой stderr. A P2-2: rfind на `}` (baseline_dupes.rs:168), тест хвостов `;`, `)`, `?;`, `) {` на границе 4/5, пересчёт дал 52 строки вместо 56, ушли 4 ключа замыканий. B P2-1: проба на 12 формах, 10 совпали с e4cdd42, две формы (MacroX, ExemptAll) теперь отказ, обе не компилируются; тест согласия access/locate.rs:208-266 держит 9 форм × 3 читателя. Файлы владельца: dacc.toml.patch применяется на 4cfb80a, dupes.txt пересчитан независимо и побайтно равен (52 строки, формат: один TAB, LF, порядок по байтам). Дубли не выросли: точных групп 217 (585) на 47789e4 против 215 (583) на 4cfb80a, find-dup-defs 15 ERROR / 75 WARNING против 14 / 74; nextest 3206 из 3206. Расхождение с исходом w-test-binaries-consolidate: тот говорит, что копии обвязки тестов в dacc-derive и dacc-rules-macro берёт база дублей, но они расходятся текстом, и шаг cargo-dupes их не видит; их ловит шаг find-dup-defs в 1.3. Не проверялось: калитка с патчем владельца и dupes.txt в отдельном дереве на 4cfb80a (вывод адаптера подтверждён побайтным пересчётом и прогоном исполнителя до afcebfb, заход B адаптер не трогал); GATE OK каждого из девяти коммитов захода B по журналам, кроме d8eab95; semver-checks; обходы с умыслом (подмена rules: через макрос или glob-импорт, комментарий внутри значения) по решению владельца от 2026-12-15 не P1 и не P2; скрытые каталоги и target сканер cargo-dupes пропускает намеренно."),
    work: crate::work::w_gate_dupes,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("5a9e0d4022dc7930b47f693f0219392822f7dd98")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P1] A P1-1. Файлы настройки cargo-dupes dupes.toml и .dupes-ignore.toml молча снимали проверку, ручки не было: ни одна ручка loosening/extra_steps.rs их не видела, в DEFAULT_FILES (loosening/quality.rs:37) их не было, проба на фикстуре дала ноль групп вместо одной."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта afcebfb по решению п. 1: оба имени в DEFAULT_FILES (loosening/quality.rs:37-44), защита не зависит от dacc.toml. Проверка: юнит a_name_matches_in_any_directory_and_a_path_only_from_the_root, интеграционные тесты quality_files_loosening.rs на правку и создание обоих файлов, мутация без .dupes-ignore.toml — 3 красных теста, коммит .dupes-ignore.toml без Dacc-Loosen отказан с loosening-unstated; запись doc/upgrade/u-1-2-0-quality-files.rs, абзац CHANGELOG и README называют оба файла.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] A P2-1. Строка stderr Failed to read не была отказом, непрочитанный файл давал ноль дублей: crates/dacc-cli/src/gate/baseline_dupes.rs:37 (FAILED_TO_PARSE), :52; докблок :9-10. Проба: .rs с байтом 0xFF дал Warning: Failed to read, код 0, группы файла пропали."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта afcebfb: отказ на любой строке stderr, что после trim начинается с Warning: (baseline_dupes.rs:57-61), отказ приводит строку. Проверка: юнит a_warning_line_in_stderr_refuses_with_that_line, мутация только Failed to parse — красный тест; на настоящем дереве stderr пуст и шаг не отказывает.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] A P2-2. Замыкающая `}` у замыканий не снималась, тело в 4 строки считалось за 5, в базе были 4 лишних ключа: crates/dacc-cli/src/gate/baseline_dupes.rs:152-153 (strip_suffix), докблок :14-16."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта afcebfb: тело режется по последней `}` члена (rfind, baseline_dupes.rs:168). Проверка: юнит a_closure_tail_after_the_last_brace_is_not_counted на хвостах `;`, `)`, `?;`, `) {` и границе 4/5, мутация strip_suffix — красный тест; база пересчитана, 52 строки вместо 56, ушли ровно 4 ключа замыканий.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] A P3-1. Ключ с именем closure свёртывает все замыкания одного fingerprint в одном файле в один ключ, новая копия рядом с известной в том же файле проходит молча: baseline_dupes.rs:121-125, :79-80. Задано исходом."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта afcebfb по решению п. 4: фраза в README адаптера называет свёртку замыканий; проверено в круге 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] A P3-2. Функция required (baseline_dupes.rs:159-168) — третья форма поле-или-отказ рядом с workspace::text и workspace::list (workspace.rs:153-165)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта afcebfb по решению п. 4: одна форма workspace::required с параметром инструмента (workspace.rs:153-165), text и list — частные случаи. Проверка: тексты отказов cargo metadata прежние, новый отказ адаптера cargo dupes output: no string|array|count key годен (круг 2).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] A P3-3. У шага dupes_report в патче владельца нет step_dupes_report_version и тайм-аута, отчёт мог идти другой версией молча."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта afcebfb: в патч добавлены step_dupes_report_version = cargo-dupes 0.2.1 и step_dupes_report_timeout = 120; патч применяется на 4cfb80a (git apply --check OK).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] A P3-4. Интеграционный тест tests/gate_cases/gate_extra_steps/baseline_dupes.rs:42-49 обещал отказ в обоих прогонах, а проверял только прогон без --full."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта afcebfb: тест проверяет отказ в прогонах gate и gate --full.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] A P3-5. Тест as_usize (json_read.rs, only_an_unsigned_integer_reads_as_a_count) не держал число больше usize."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта afcebfb: тест json_read проверяет usize::MAX как Some и usize::MAX с приписанным нулём как None.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] B P2-1. Калитка принимала голую запись с пробелом после RulesEntry:: и с переносом перед Exempt, а на e4cdd42 отказывала: crates/dacc-cli/src/record.rs:300-314 (entry_form, bare по value.starts_with) и crates/dacc-cli/src/gate/rules.rs:189-193 (entry_of). Вреда не было, ручка ослабления читала такие записи как Exempt и раньше."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4cfb80a по решению п. 1: вердикт возвращён к e4cdd42, bare_entry_of (gate/rules.rs:195) судит по сырому префиксу RulesEntry::Macro и RulesEntry::Exempt, record::entry_form возвращает Option<Entry>. Проверка: тест согласия access/locate.rs:208-266 — 9 форм × 3 читателя, мутация без сырого префикса и мутация префикса RulesEntry:: красные; проба на 12 формах — 10 совпали с e4cdd42, MacroX и ExemptAll теперь отказ (не компилируются, решение это разрешает).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] B P3-1. Изменился текст ответа where на формах, которые калитка отвергает: crates/dacc-cli/src/access/locate.rs:132-141 (MacroX, Exempt без пути)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4cfb80a: rules_entry (access/locate.rs:133-145) снова contains Exempt, затем contains Macro, как на e4cdd42, MacroX в тесте согласия; проверено в круге 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] B P3-2. read_dir_records сначала читала все файлы, потом разбирала, причина отказа могла смениться: crates/dacc-cli/src/record.rs:41-52, :64-67."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4cfb80a: read_dir_parsed (record.rs:22-55) читает и разбирает файл за файлом, построчно как read_all в gate/intake.rs на e4cdd42; тест a_directory_of_records_is_read_and_parsed_file_by_file.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] B P3-3. Место хвоста digest.rs:306-311 сводилось без смены текста, в intake.rs:155 можно взять and_more: crates/dacc-cli/src/access/digest.rs:306-311."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4cfb80a: digest.rs:306-309 идёт через head_and_more, gate/intake.rs:155 через and_more; байты те же, тесты не правились, проверено в круге 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] B P3-4. Имена шагов CHANGELOG и DIRECTIVES в regen.rs свели наполовину: crates/dacc-cli/src/regen.rs:58-61 и crates/dacc-cli/src/gate/freshness.rs:136."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4cfb80a: DIRECTIVES, WORKSPACE и CHANGELOG определены один раз (gate/freshness.rs:49,52,142), regen.rs берёт их оттуда; ERROR find-dup-defs по CHANGELOG ушёл, WORKSPACE в gate/rules.rs:232 — другое понятие.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] B P3-5. Вторая проверка позиции journal.toml#N строже entry_number: crates/dacc-cli/src/journal_void.rs:80-83 (is_position, только цифры) и crates/dacc-journal/src/fold.rs:168 (entry_number, parse usize); journal.toml#+5 даёт Some(5) и false."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принята без правки по решению п. 6: расхождение было до работы, проверка строгая намеренно; в диффе 4cfb80a не трогалась.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] B P3-6. Две разные функции entry_of: crates/dacc-cli/src/gate/rules.rs:189 и crates/dacc-cli/src/loosening.rs:349, find-dup-defs даёт WARNING."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 4cfb80a: функция калитки названа bare_entry_of, WARNING entry_of из find-dup-defs ушёл.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 P3-N1. Абзац адаптера в CHANGELOG 1.2.0 описывал отказ по stderr по-старому (Failed to parse) и тело члена без хвоста замыкания: CHANGELOG.md:92, :97-99 против crates/dacc-cli/src/gate/baseline_dupes.rs:57-61 и :168."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 5ee0488: фраза об отказе на строке stderr с Warning: после trim, с приведением строки, и фраза о теле между первой `{` и последней `}`; emit all --check fresh, GATE OK.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 22),
);
