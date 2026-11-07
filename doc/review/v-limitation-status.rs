use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-limitation-status",
    title: NonEmptyStr::new("Статус ограничения Live, Accepted, Resolved: схема, сверка, слой доступа, записи перехода"),
    angle: NonEmptyStr::new("Первое чтение — c4d5a82 (дерево равно снимку cba65ea), восемь находок. Повторное чтение — e59f7e0 поверх 12dabe0: диф правок целиком (optional.rs, access/limitation.rs, facts.rs, plan.rs, тесты dacc-cli и dacc-scan, u-1-1-0-limitation-status, GUIDE.md, CHANGELOG.md, DACC.md, upgrade-steps.txt, срез s-1-1-0-limitation-lifecycle) и поиск ripgrep оставшихся обещаний храповика вне ADR. Прогоны на e59f7e0: nextest -p dacc-work -p dacc-scan -p dacc — 418; nextest -p dacc-cli --bins --test limitation_accepted — 366, новые тесты unreadable и show снятого среди прошедших; nextest -p dacc-doc — 16; test --workspace --doc — 238, атак 141, ровно пол; check -p frozen-facade -p frozen-registry — зелёный, examples/ не тронуты; emit all --check — свежо; rules — 16 членов; drift — чисто; cargo dacc upgrade: 27 обязательных с 0.6.0, 8 с 1.0.0; how 896 и 834 байт. Чтение CLI проверил собранным бинарём на временном репозитории в своём каталоге: const, условие и полный путь фасада. Границы следующих плановых работ (храповик, граница Resolved в GUARANTEES.md) судил по одному признаку: перестали ли поставляемые тексты переобещать."),
    work: crate::work::w_1_1_0_limitation_status,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("e59f7e0fa9035172ca176f376a207a5f047256b6")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[высокая] Граница W1–W2 не названа там, где читает потребитель: запись перехода u-1-1-0-limitation-status (subject и how), порождённые CHANGELOG.md и upgrade-steps.txt, GUIDE.md:27 и rustdoc LimitationStatus (optional.rs:147,152-153,161-163,169-170,188-189) описывали храповик и границу в GUARANTEES.md как действующие, хотя реестр собирается с живым l-tool-version-drift при приземлённой w-tool-version-check, а Resolved на неприземлённую работу Specification собирается (limitation_accepted_build.rs:175)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Проверено на e59f7e0 чтением дифа и ripgrep: subject и how записи перехода, оба блока CHANGELOG, upgrade-steps.txt, вводный абзац и раздел 10 GUIDE.md и три доккомментария optional.rs описывают только схему и статус и говорят «Resolved(w) пока не сверяется с журналом»; ссылки на GUARANTEES.md в rustdoc больше нет, граница названа в ADR-2026-078. Обороты «does not build while a live», «must be landed with», «refusal of a live limitation» вне ADR остались только в исходе среза храповика — это план, не обещание поставки. Свежесть порождённого подтверждена emit all --check и тестом shipped_upgrade_steps_are_fresh.") },
        },
        Finding {
            text: NonEmptyStr::new("[средняя] DACC.md:202 учил форме accepted: Some(NonEmptyStr::new(…)), которая с c4d5a82 не собирается."),
            state: FindingState::Resolved { note: NonEmptyStr::new("DACC.md:202 учит status: LimitationStatus::Accepted(NonEmptyStr::new(…)), ссылается на решения 77 и 78 и называет границу чтения unreadable; ripgrep прежней формы по crates/, корневым документам, site/src и examples/ ничего не находит.") },
        },
        Finding {
            text: NonEmptyStr::new("[средняя] Числа GUIDE.md (:58-59, :65, :531-532: 26 и 7 обязательных) устарели от нового обязательного шага."),
            state: FindingState::Resolved { note: NonEmptyStr::new("GUIDE.md называет 27 (19 и 8) с 0.6.0 и 8 с 1.0.0, перечень раздела 10 включает limitation-status; cargo dacc upgrade 0.6.0 1.1.0 и 1.0.0 1.1.0 на e59f7e0 отвечают теми же 27 и 8.") },
        },
        Finding {
            text: NonEmptyStr::new("[средняя] Принятое ограничение через const или условие читалось командами как live: ls --status accepted его не выдавал, status не считал, а документация чтения утверждала равенство с компилятором."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Чтение узнаёт ровно три литеральные формы, иное — unreadable в ls, show и --status; документация limitation.rs, facts.rs и DACC.md:202 говорит, что команды читают текст, а не вычисляют. Проверено тестами any_other_expression_is_unreadable и a_status_that_is_not_a_literal_form_is_unreadable (прошли) и бинарём e59f7e0 на временном репозитории: const и условие — unreadable, не live. Остаток — новая находка о status и полном пути.") },
        },
        Finding {
            text: NonEmptyStr::new("[низкая] «У записи одно состояние» (optional.rs:142) не держится для Resolved: снятое ограничение, которое ещё объявляет живая работа Divergence, собирается (consistency.rs:242 судит только Accepted)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Код не менялся: сочетание отнесено к работе храповика по плану выпуска. По признаку переобещания: rustdoc LimitationStatus на e59f7e0 прямо говорит, что такое сочетание собирается и что «одно состояние» для Resolved держит только тип; поставляемые тексты больше не обещают иного.") },
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Прежний словарь: ошибка сборки plan.rs:417 «… has a reason … remove the reason», её документация plan.rs:397-400, сводка CHANGELOG.md:37-38 и :50-51 без решения 78 и оговорки о репетиции."),
            state: FindingState::Resolved { note: NonEmptyStr::new("plan.rs:417 называет LimitationStatus::Accepted и «change the status», документация говорит о поле status, тест скана сверяет новый текст (прошёл); сводка CHANGELOG называет решения 77 и 78, оговорку о репетициях и то, что Resolved(w) пока не сверяется. ripgrep «remove the reason» и «has a reason and a live» вне ревью пуст.") },
        },
        Finding {
            text: NonEmptyStr::new("[низкая] Документация теста limitation_accepted.rs:255-256 обещала show снятого, которого тест не проверял."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Документация теста больше не обещает снятого; новый тест show_names_the_work_of_a_resolved_limitation проверяет show, show --format json и ls --format json снятого ограничения: состояние resolved и работа w-001. Прошёл в nextest dacc-cli.") },
        },
        Finding {
            text: NonEmptyStr::new("[низкая] s-1-1-0-limitation-lifecycle.rs:10 — max_radius Crate при храповике радиуса Contract; сверка consistency.rs:21 не пустила бы такую работу в срез."),
            state: FindingState::Resolved { note: NonEmptyStr::new("max_radius среза — BlastRadius::Contract; реестр собирается (nextest -p dacc-doc, 16).") },
        },
        Finding {
            text: NonEmptyStr::new("[средняя] Новая, от правки F4: законное принятое ограничение, записанное полным путём, читается unreadable, и cargo dacc status о нечитаемых молчит. Форма dacc::LimitationStatus::Accepted(dacc::NonEmptyStr::new(…)) или dacc_work::LimitationStatus::Accepted(dacc_core::NonEmptyStr::new(…)) собирается как Accepted, так пишут собственные фикстуры сборки DACC (crates/dacc-scan/tests/limitation_accepted_build.rs:60,77), и к полному пути подталкивает how записей перехода («dacc_work::LimitationStatus with the layers, dacc::LimitationStatus on the facade», doc/upgrade/u-1-1-0-limitation-status.rs:11), не говоря, что тип надо импортировать и писать без пути; при этом форма узнаётся только с началом LimitationStatus:: (crates/dacc-cli/src/access/limitation.rs, fn form). Воспроизведение бинарём e59f7e0 на временном репозитории: запись с полным путём фасада — ls limitation «unreadable», а status отвечает «accepted limitations: 1» по одной литеральной записи и ни словом не называет три нечитаемые (полный путь, const, условие), хотя каждая может быть принятой. Видимость в status — единственная защита принятия (DACC.md:202). Нужно либо узнавать пути dacc::, dacc_work:: и dacc_core::, либо сказать в how и DACC.md, что LimitationStatus и NonEmptyStr пишут без пути, и в любом случае назвать число нечитаемых в status."),
            state: FindingState::Open,
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 7),
);
