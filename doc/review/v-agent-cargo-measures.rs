use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-agent-cargo-measures",
    title: NonEmptyStr::new("Два круга по w-agent-cargo-measures: круг 1 по 56f84d3 — НЕ ГОДНО (P2 ×4, P3 ×5), круг 2 по правке 41d0909, b584683, 25109cb — ГОДНО С ЗАМЕЧАНИЯМИ (P3 ×3); все двенадцать находок закрыты, последняя правка 6de5dd8 сверена дирижёром"),
    angle: NonEmptyStr::new("Круг 1 по 56f84d3 (родитель 1ac92b5): побайтное равенство прежних секций — старый скрипт из 1ac92b5, шесть секций (turns, targets, weeks, expiry, cargo, batch) на пяти подкаталогах архива, с --hint и без, сверка cmp и кодов выхода, различий нет; unittest в tools/agent-usage — 42 теста. Мутации в копиях вне дерева: ключ повтора вынесен за цикл по файлам валит test_repeats_count_in_one_file_and_not_across_files, operations(cmd) >= 1 валит test_chains_and_output_to_a_file, снятие защиты скриптов в tools/agent-usage/turn_measures.py:1107 тесты не валит (P3-5). Пробы на синтетических журналах: повтор главного файла и субагента (turn_measures.py:1095-1096), запуск после тела heredoc (:104-106, :983-988), скрипты по слову теста где угодно (:997-999, :1107), обёртка без глагола (:1071-1084), отказ хука (:1105-1111), формы раннера (RUNNER, :972; crates/dacc-cli/src/access/run_args.rs:69-75). Числа круга 1: подкаталог 1 архива — повторов 17 по файлам против 30 по сессиям, запусков после heredoc 120 сырых и 1 через раннер при 911 учтённых, не меньше 20 из 50 скриптов начинаются с чтения. Круг 2 по 41d0909, b584683, 25109cb: те же шесть секций × пять подкаталогов, 60 пар, все совпали по cmp и кодам выхода; 47 тестов, OK; мутации M1 (сессия по файлу), M2 (без вырезания heredoc), M3 (без защиты скриптов), M4 (без префиксов), M5 (без отказов хука), M6 (без <<-), M8 (без CODE_FLAG) валят свои тесты, M7 (защита кавычек в strip_heredocs, turn_measures.py:1113) выживает — P3-1 круга 2. Пробы: ключ сессии (:548, :1217-1219), strip_heredocs (:1103-1125), launched_script (:1150-1168), отказы хука (:1195-1198), строки «после heredoc», «без глагола», «по пути» (:1200-1208); ложных срабатываний у heredoc внутри git commit и python3 нет; на архиве, подкаталог 1, 267 запусков после heredoc, все в позиции команды. Числа секции на архиве: подкаталог 1 — 911 запусков, скриптов 50, по пути 23, без глагола 4, после heredoc 267, повторов 30; подкаталог 2 — 9 запусков, скриптов 1, после heredoc 2. Правка 6de5dd8 (после круга 2) сверена дирижёром: 49 тестов, равенство шести прежних секций × пять подкаталогов 30 из 30, основные меры не менялись; на подкаталоге 1 скриптов по пути 24 из 911."),
    work: crate::work::w_agent_cargo_measures,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("6de5dd877bb26f672afbe0a4d4f25e3ac34bc603")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2-1] tools/agent-usage/turn_measures.py:1095-1096: повтор считался в файле журнала, а исход требует «в одной сессии»; субагенты лежат в своих файлах, мера занижена примерно вдвое (подкаталог 1 архива: 17 против 30), ориентир «вдвое меньше повторов» мог выполниться из-за определения; тест (test_turn_measures.py:430) случай не ловил."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта 41d0909: повтор считается в сессии — главный журнал с журналами его субагентов; ключ сессии Transcript.session задаёт Context.transcripts (turn_measures.py:548, :1217-1219); подпись строки изменена, тест на главный файл и субагента одной сессии добавлен, мутация M1 его валит. Подкаталог 1 архива: 30 из 911."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P2-2] turn_measures.py:104-106, :983-988: запуски после тела heredoc не видны, scan останавливается на <<; потеряно около 12% запусков на архиве (подкаталог 1) и около 25% на живом журнале, доля цепочки занижена, доля через раннер искажена в неизвестную сторону."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта 41d0909 решением дирижёра: основные меры считаются прежним разбором ради сопоставимости с базой w-agent-verdict, слепое место вынесено отдельной строкой «запуски после тела heredoc» с числами по классам (strip_heredocs, turn_measures.py:1103-1125, строка :1200-1203; README дополнен). Мутации M2 и M6 валят test_runs_after_the_body_of_a_heredoc; подкаталог 1 архива: 267 запусков, все в позиции команды."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P2-3] turn_measures.py:997-999, :1107: «разовые скрипты» в основном считали чтение и правку файлов .py и .sh (слово теста где угодно в строке); на подкаталоге 1 архива не меньше 20 из 50 «скриптов» начинались с чтения, поиска или git, ориентир «вдвое меньше скриптов» судил шум."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта b584683 и 25109cb решением дирижёра: основная мера прежняя ради сопоставимости, запуск скрипта по пути или интерпретатором — отдельной строкой (launched_script, turn_measures.py:1150-1168, строка :1206-1208): b584683 снимает префиксы и ключи интерпретатора, 25109cb снимает условие «та же часть называет тест» (decisions-all.md, круг 1, п. 6: строка уже внутри основного правила, NAMES_TEST не менялся). Мутации M4 и M8 валят тесты. Подкаталог 1 архива: 23 из 50."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P2-4] turn_measures.py:1071-1084, :1107: вызовы обёртки проекта без глагола в строке (tools/agent/test и подобные) выпадали из мер целиком, хотя за ними раннер; доля через раннер у пилота с такой обёрткой не видела бы раннера."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта 41d0909 решением дирижёра (слепые места — отдельными строками): строка «wrapper calls with no verb» печатается только с --hint (turn_measures.py:1204-1205), абзац в README, мутация M3 это проверяет; без --hint строки нет."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3-1] turn_measures.py:1105-1111: вызов, отклонённый PreToolUse-хуком, считался сырым запуском; в живом журнале один из десяти сырых запусков не выполнялся, доля выходила 50% вместо 100%."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта 41d0909: отказы хука вне всех мер, отдельная строка (turn_measures.py:1195-1198); у базы хука не было — сопоставимость не задета. Мутация M5 валит test_calls_refused_by_a_hook_did_not_run."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3-2] turn_measures.py:1078-1084: одна строка — один запуск, класс решает первый запуск (cargo dacc run check && cargo test даёт 1 из 1, сырой cargo не виден); в README.md:88 этого нет."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта 41d0909: сказано в docstring run_class (turn_measures.py:1087-1090) и в README; поведение прежнее, ради сопоставимости."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3-3] turn_measures.py:977, :1083: признаки «в файл» и «обёртка» берутся со всей строки, а не с запуска (cargo clippy; cargo fmt > fmt.log засчитан clippy; cargo test; ls run.sh с --hint даёт класс обёртки), cargo test &> out.log в файл не засчитан."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта 41d0909: поведение прежнее, ради сопоставимости с базой; названо в README, в тесте — комментарий у cargo clippy; cargo fmt > fmt.log."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3-4] turn_measures.py:972, crates/dacc-cli/src/access/run_args.rs:69-75: cargo dacc run --format json test и cargo +nightly dacc run test CLI принимает, а мера не видела (запуск не учтён ни в одном классе)."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта 41d0909 решением дирижёра (форма cargo +tc dacc run [--format X] глагол): RUNNER принимает тулчейн и --format X перед глаголом, используется только при with_runner, секцию cargo не задевает; тест добавлен."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3-5] turn_measures.py:1107: защита скриптов от строк с запуском ничем не держалась — мутация без not any_rx.search(bare) and оставляла все шесть тестов Runner зелёными."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта 41d0909: в test_one_off_scripts_per_hundred_runs добавлены строка ./gate.sh && cargo fmt и обёртка без глагола с --hint; мутация M3 валит тест."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3-1, круг 2] turn_measures.py:1113: защита от << в кавычках в strip_heredocs ничем не держалась — мутация M7 (if False) оставляла все 14 тестов Runner зелёными; без защиты echo с << в кавычках и следующий heredoc глотали остаток, запуск терялся."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта 6de5dd8: в test_runs_after_the_body_of_a_heredoc добавлена строка с << в кавычках, затем heredoc и cargo check; ожидается на один запуск после heredoc больше; мутация M7 валит именно этот тест (сдача исполнителя, Дополнение 3). Сверено дирижёром."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3-2, круг 2] turn_measures.py:1157: launched_script брал scan(cmd).parts, а scan останавливается на <<, поэтому скрипт по пути после тела heredoc был в основной строке скриптов и не был в новой (живой журнал — 11 из 71, подкаталог 1 архива — 1 из 23)."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта 6de5dd8: launched_script получает остаток без тел heredoc (одно вырезание на вызов, общее для трёх мест); новый тест test_a_script_after_a_heredoc_body_is_run_by_its_path, мутация launched_script(cmd) его валит; основные меры не менялись; подкаталог 1 архива: по пути 24 из 911. Сверено дирижёром."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3-3, круг 2] turn_measures.py:1196, :1201, :1204: края новых строк — вызов обёртки до heredoc с запуском после него попадал в две строки («без глагола» и «после heredoc»); отказанный запуск после тела heredoc не попадал ни в одну строку при обещании README считать отказы по классам; запуск после here-string <<< не виден ни в одной строке, README молчал."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта 6de5dd8: отказ хука классифицируется и по остатку после вырезания, «без глагола» считается только при отсутствии запуска после heredoc, двойного счёта нет; тесты — отказанный запуск после heredoc в test_calls_refused_by_a_hook_did_not_run и test_a_wrapper_before_a_heredoc_with_a_run_after_it_is_counted_once, мутации «отказ только по found» и «no_verb без elif» валят свои тесты; README: <<< не режется, запуск после него не виден ни в одной строке. Сверено дирижёром."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 22),
);
