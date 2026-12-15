use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-test-tiers",
    title: NonEmptyStr::new("Первый круг по e84f720: без ключа слова nextest и ярусы прежние, с ключом на ярусе коммита уходит --profile <имя> без --ignore-default-filter и локально, и на машину; ручка ловит ввод и смену; тесты не пусты (две мутации красят). Счёт бинарей вердикта не срезает цвет ANSI и на цветном журнале даёт binaries 0 — изменения нужны"),
    angle: NonEmptyStr::new("git diff 1382424 e84f720 (22 пути) против исхода w-test-tiers, ADR-2026-084, l-commit-tier-subset и решений дирижёра, в том числе после w-remote-tests. Копия дерева e84f720 со своим каталогом сборки: мутации M2 (tier_profile без !self.full — красит the_full_gate_with_the_key_keeps_the_ten_pinned_words) и M1 (nextest_args не видит профиль — красит 4 теста: модульный a_profile_replaces_the_filter_override_and_names_itself, два в gate_test_profile, with_the_profile_key_the_machine_gets_the_profile_and_not_the_filter_override); откат — зелёное. Проба настоящего nextest 0.9.137 на временном workspace: строка Starting с профилем, цветная строка при CARGO_TERM_COLOR=always, опечатка в binary_id — громкий отказ разбора, переопределения priority профиля default с binary_id чужого пакета не мешают -p <пакет> --profile mutants. Полную калитку и машину не гонял."),
    work: crate::work::w_test_tiers,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("e84f7204e065904433a0ac31f9ff8d27eaf8637a")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] Число бинарей вердикта читается из сырых строк журнала: crates/dacc-cli/src/access/nextest_skips.rs:31 подаёт text.lines() в profile_binaries без среза ANSI, а :39 требует line.starts_with(\"Starting \"). Число тестов в той же функции берётся из digest_parse, который цвет срезает (digest_parse.rs:54-56). Калитка не снимает CARGO_TERM_COLOR (gate/runner.rs чистит только GIT_*, RUSTUP_TOOLCHAIN*, NEXTEST*), а nextest 0.9.137 читает его как --color. Настоящая строка этого nextest при CARGO_TERM_COLOR=always: ESC[32;1m    StartingESC[0m ESC[1m2ESC[0m tests across ESC[1m2ESC[0m binaries (ESC[1m1ESC[0m test and ESC[1m1ESC[0m binary ESC[33;1mskippedESC[0m via ESC[1mprofile.fast.default-filterESC[0m). Профиль исключил бинарь, а вердикт напишет binaries 0 — ложный смысл «профиль ничего целиком не исключил». Цветной журнал проект поддерживает явно (tests/gate_nextest.rs:154 a_colored_log_is_still_read_by_the_digest). Сегодня локально это закрыто чужим дефектом: при цвете калитка падает на шаге атак (attacks log is inconsistent: заголовок Doc-tests цветной), но прогон на машине идёт с окружением dacc.testEnv, а журнал атак — локальный, и там путь до ложного вердикта открыт. Исправить: пропускать каждую строку через digest_text::clean_line (strip_ansi) до profile_binaries и добавить цветную строку выше в модульный тест nextest_skips.rs:52."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[P3] README вводит в заблуждение в двух местах. crates/dacc-cli/README.md:100: образец вердикта skipped tests 1, binaries 21, а профиль fast исключает 20 бинарей и только по binary_id; настоящий вердикт dacc с ключом будет skipped tests 0, binaries 20. Образец с 21 противоречит строке :105 (20 binaries) и принятому отклонению. README.md:97: the nightly tier run every test always — у ночного яруса нет встроенного шага тестов, а mutants идёт профилем mutants без трёх e2e (.config/nextest.toml, профиль mutants). Исправить: образец skipped tests 0, binaries 20 и убрать ночной ярус из перечня «гоняют все тесты»."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[P3] Записи расходятся с принятым поведением. doc/limitation/l-commit-tier-subset.rs, статус Accepted: «Вердикт коммита называет число тестов вне профиля». После принятого отклонения вердикт называет пропущенные тесты внутри запущенных бинарей и число исключённых бинарей, а число тестов в них не называет (nextest его не считает). Для fast это skipped tests 0, binaries 20, и запись обещает больше, чем даёт вердикт. Исход doc/work/w-test-tiers.rs:11 называет снятие ключа ручкой ослабления, а решение дирижёра и код (loosening/commit_test_profile.rs:12-20) снятие пропускают свободно. По смыслу код прав: снятие возвращает все тесты. Исправить: текст ограничения («число бинарей вне профиля и пропущенных тестов») и оговорка о снятии ключа при посадке."),
            state: FindingState::Open,
        },
        Finding {
            text: NonEmptyStr::new("[P3] Тест «ни один крейт не без тестов» (crates/dacc-cli/tests/nightly_wrappers.rs:240-262) сверяет текст, а не список nextest. Он считает файлы crates/*/tests/*.rs и префиксы binary_id исключения и требует left < tests. Комментарий :241 обещает учёт модульных тестов в src, но код их не считает. Члены рабочего пространства вне crates/ (doc, examples) он не видит, а крейт, у которого имя каталога не совпадает с именем пакета, молча пропускает. Любую правку списка, не повторённую в HEAVY, раньше ловит точная сверка :236. Сегодня тест верен: каталоги совпадают с пакетами, у dacc-rules-macro остаются 9 из 10, у dacc-derive не исключено ничего. Исправить: поправить комментарий :241 под код или считать бинари по cargo metadata."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 16),
);
