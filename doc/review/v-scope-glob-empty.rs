use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-scope-glob-empty",
    title: NonEmptyStr::new("Независимое ревью отказа калитки на мёртвом шаблоне области и тестовом пути"),
    angle: NonEmptyStr::new(
        "Два круга. Круг 1: снимок 62d94641, родитель 0727ac3, одна находка Open. Круг 2: снимок 392e397 (refs/dacc/reviewed/w-scope-glob-empty, родитель 0727ac3), находки ниже — на нём. Рабочее дерево совпадает с каждым снимком: git hash-object каждого файла правки равен blob снимка. Каждый вопрос — запуском cargo-dacc rules, gate, status и msg-check --range на пробных git-репозиториях вне дерева (по образцу rule_pattern_empty.rs). (1) Счёт: включающий шаблон, исключение, тестовый путь; production_only и #![cfg(test)]; members и applies; сумма по членам; правило, пустое целиком. (2) Ложные отказы: build.rs и benches/**, которых нет; исключение без файлов; вложенное исключение; тестовый путь вне области; записи known; один член; негодный шаблон; **, *, ?, [ и обратная косая; дубликат. (3) Меры: ForbiddenPattern, MarkerNear и PatternInventory с собственной областью, FileLines, NoModRs и TestLocality с областью правила. (4) Настоящие правила: cargo dacc rules в DACC; копия рабочего дерева AngaraBase (tar без .git, git init в каталоге ревьюера) на обоих снимках и на коде до правки; повтор находки D5 пилота. (5) Тексты line, reason, fix и итоговой строки. (6) Цена исправления: какую ручку ослабления даёт снятие или переписывание мёртвого шаблона. (7) Verdict и semver: rg по дереву, E0027 rustc на пробном файле, cargo check --workspace --all-targets, сборка крейта пилота с check_crate! и крейта реестра пилота против исходников снимка. (8) Анти-вакуум на копии git archive каждого снимка, CARGO_TARGET_DIR в каталоге ревьюера. Круг 1: семь порч. Круг 2: те же семь, четыре порчи координатора и две разведённые порчи applies, с --no-fail-fast. Цели: dacc-rules lib и tests, unit-тесты бинарника gate::rules и hint, интеграционные rule_pattern_empty, rule_scope_empty, gate_rule_tests_field, gate_rule_scope, rules_command, gate_walk_targets, gate_pattern_inventory, gate_required_attr. Дерево репозитория не тронуто, кроме этой записи."
    ),
    work: crate::work::w_scope_glob_empty,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("392e397396ab53ad0728810f79c3b3ef2eb42496")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Подсказка fix и итоговая строка отказа не были приспособлены к отказу по шаблону (находка Open круга 62d94641). hint.rs строил «<что> of <правило> matches no file: correct it or remove the rule». Для исключения, шаблона из одних тестовых файлов и шаблона, вычеркнутого исключением, это неверно, и совет снять правило лишний. GENERAL и итоговая строка советовали снять правило, а дубликат шаблона давал две одинаковые строки и расходящийся счёт: «workspace: 2 violations» против «rules: 1 violations», в JSON 1 и 2."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 392e397 исправлено, пробы с собранным снимком. Исключение !benches/** при области src/**: «fix: the exclusion `!benches/**` of r-s matches no file the scope selects: correct the pattern or remove it». tests/** у ForbiddenPattern при production_only=true: «… matches no file the rule scans: correct the pattern or remove it». Так же у src/gen/** при !src/gen/**, у файла с #![cfg(test)] и у тестового пути («… the crate has: …»). Область, мёртвая целиком, — прежний текст «correct it or remove the rule», с членами и без. Подсказку строит ветка PATTERNS (hint.rs:292, 303-309). Несколько нарушений: «fix: correct each scope, pattern or test path the list above names, or remove it» (hint.rs:293) и «… among them a rule scope, pattern or test path that matches no file …» (rules.rs:278). То же на копии AngaraBase. Дубликаты src/ghost/** ×2, !src/zz/** ×2 и **/tests_*.rs ×2 дают три строки и «3 violations», JSON violations 3 и 3. Один дважды записанный src/ghost/** — ветка единственного нарушения с точной подсказкой (BTreeSet named, scope.rs:121-123). Порчи: без ветки PATTERNS краснеют hint::tests::a_dead_pattern_fix_names_what_it_selects_and_keeps_the_rule и 9 тестов rule_pattern_empty. Без дедупликации — gate::rules::scope::tests::a_pattern_written_twice_is_dead_once и a_pattern_written_twice_is_named_once."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Счёт каждого вида элемента соответствует заявлению (live.rs, check.rs:186-199), документация поля и модуля — коду."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Включающий шаблон считается по файлам, которые правило сканирует. Под production_only=true мёртвы tests/** при tests/it.rs и src/only_test.rs с #![cfg(test)]. Мёртв и src/gen/** при !src/gen/**. Исключение считается по файлам включающих шаблонов. Живы !src/foo_tests.rs и !src/only_test.rs при production_only=true и при false. Мёртвы !src/generated/** без каталога, !benches/** при области src/** и !tests/** при области src/query/**. Вложенное !src/gen/g.rs рядом с !src/gen/** на 392e397 живо (RULES OK), и теперь так и написано: live.rs:15-17, check.rs:31-33, CHANGELOG («other exclusions do not count, so an exclusion nested in a wider one stays live»), s-rules-entry.md:253-257. Тестовый путь считается по файлам крейта, в том числе вне области: benches/** при src/** жив. Запись говорит «whether or not the scope reaches them». Подстановки ** в середине, * и ? считаются верно, src/q??/*.rs мёртв. Меры: ForbiddenPattern, MarkerNear, PatternInventory, NoModRs, FileLines и TestLocality. У RequiredAttr и PubModCount нет ни области, ни tests. cargo dacc rules на копии пилота — 4,2 с. Цена самого счёта против кода до правки отдельно не мерилась."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Члены: шаблон живёт по сумме членов, в члене вне members счёт нулевой (live.rs, applies)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 392e397 новый a_pattern_is_counted_over_the_members_the_rule_names покрывает включающий шаблон и тестовый путь. Порча applies у тестовых путей краснит его и unit-тест a_member_the_rule_does_not_reach_counts_zero_everywhere. Вопрос координатора про applies включающего шаблона: порча «applies || не исключение» краснит только тот unit-тест, а все 11 тестов rule_pattern_empty зелёные. На уровне калитки она эквивалентна. В члене вне members read_source отдаёт hits None (check.rs:276), seen пуст, счёт ноль при любом applies. Unit-тест краснеет лишь потому, что подаёт непустой scanned при applies=false — в калитке так не бывает. Но то же выражение live.rs:57 ведёт и исключения, а для них applies не избыточен. Порча «applies || исключение» тоже краснит только unit-тест. Проба на двух членах: правило members=beta со scope src/**, !src/gen/**, src/gen есть только у alpha. На 392e397 — «the exclusion `!src/gen/**` matches no file the scope selects», у порченого бинарника — RULES OK. Поведение верно, интеграционного сценария на исключение с членами нет. Совет — добавить его рядом с тестовым путём."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Правило, пустое целиком, называется одной строкой; rules, gate и status называют одно и то же (общий judge)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 392e397: r-s со scope src/**, src/a/**, !src/c/** и tests **/tests_*.rs, рядом r-t со scope src/qeury/**. cargo dacc rules — четыре строки. r-t одной строкой «the scope `src/qeury/**` matches no file the rule scans … correct the scope or remove the rule», r-s по строке на вид. gate — те же строки с префиксом workspace: и «GATE FAIL: rules: 4 violations in the tree, among them a rule scope, pattern or test path that matches no file … [rule-scope-empty]». status в круге 1 называл те же строки, judge не менялся. Перечень идёт сначала от empty_scopes, потом от empty_patterns. Калитка сортирует errors, у команды rules это косметика. Порча без пропуска правил, пустых целиком, краснит 13 тестов: unit a_rule_dead_as_a_whole_is_left_to_the_scope_check, a_scope_dead_as_a_whole_is_not_repeated_per_pattern, тесты rule_scope_empty и rules_command::an_empty_rule_scope_is_refused_with_its_code."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Законно мёртвые сегодня шаблоны отказывают (build.rs и benches/**, которых ещё нет, защитное исключение, тестовый путь по соглашению об именах); цена исправления неодинакова."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Так решено исходом работы и названо в записи: «a project whose rules carry a dead pattern fails the gate after this upgrade». Каждый названный шаблон и правда ничего не выбирает, поэтому это не ложный отказ. Способа сохранить шаблон «на будущее» нет. В круге 1 цена исправления не была названа, на 392e397 запись u-1-1-0-scope-pattern-empty и CHANGELOG её называют. Проверено msg-check --range на пробе: коммит меняет правило, Dacc-Loosen нет. FileLines: снять мёртвый src/ghost/** — «loosening-unstated … dacc.rules scope narrowed: r-s removed `src/ghost/**`». Переписать его в src/gh/** — «scope changed: … removed `src/ghost/**`, added `src/gh/**`». Снять мёртвое !src/gen/**, один мёртвый тестовый путь или все тестовые пути — «MSG-CHECK OK». Контроль: добавленное исключение — scope narrowed. ForbiddenPattern с собственной областью: снять мёртвый включающий — scope narrowed, исключение и тестовый путь — OK. Запись говорит ровно это: «removing a dead exclusion or a dead test path … costs nothing, but removing or rewriting a dead include pattern … needs a Dacc-Loosen trailer (scope narrowed, scope changed)»."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Пилот AngaraBase и DACC: на настоящих правилах."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "DACC: cargo dacc rules — «RULES OK (14 members checked)». В dacc.rules DACC два правила без области и тестовых путей, на самом DACC проверка вакуумна. Копия рабочего дерева пилота (5baa384 и незакоммиченные правки клона), клон не тронут. Код до правки (порча, убирающая empty_patterns из empty) — одно нарушение: benches/value_clone_fanout.rs у r-allow-clippy-justified, оно от обхода целей крейта. 62d94641 и 392e397 — по 15 нарушений: прежнее и 14 мёртвых шаблонов. Восемь из них — тестовые пути **/*_test.rs и **/*_tests_*.rs у r-critical-path-no-expect, r-critical-path-no-panic, r-prod-expect и r-prod-unwrap. Шесть — исключения !src/bin/** ×2, !**/tests/** ×2 и !**/*_test.rs ×2. Включающих среди них нет. Все 14 мертвы на деле, это проверено find. Файла *_test.rs нет ни в одном члене. *_tests_*.rs есть только у engine-storage, вне members этих правил. src/bin нет у engine-sql и engine-catalog, каталогов tests под exec и vector нет. Это защитные соглашения, а не опечатки, и снять их бесплатно (находка о цене). Повтор D5 (PILOT-REPORT.md:417, zz_missing_file.rs в области r-critical-path-no-panic): «the scope pattern `src/query/sql/zz_missing_file.rs` matches no file the rule scans in any member», код до правки молчал."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Негодный шаблон не принимается молча; записи known, неразборчивый файл, один член."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "live.rs пропускает шаблон, который не разбирается. Но src/[ab].rs и шаблон с обратной косой отказывают раньше: emit rules и rules дают «… reserved character … [rules-not-read]». Есть и parse_rules (project.rs:133), и Reach/Judge::compile (check.rs). Отсутствующий ключ калитка считает мёртвым (unwrap_or(0) в scope.rs), то есть закрыто наглухо. Запись known на файл мёртвого шаблона даёт обе строки: «allow entry names a file that is not among the scanned sources» у члена и мёртвый шаблон у workspace. Инвентарь со scope src/a.rs, src/b.rs без src/b.rs называет шаблон, а при оставленном закреплении — ещё и «the inventory expects 1 occurrence, found 0». Шаблон, чей единственный файл не разбирается, получает строку о мёртвом шаблоне рядом с ошибкой разбора (на 392e397 так же). Это шум, а не сокрытие: калитка и так отказывает. Один член работает как два. Член без .rs через cargo не собрать: emit workspace отказывает."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Публичный API: Verdict получил pattern_files; в круге 1 — без #[non_exhaustive]."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "На 392e397 Verdict помечен #[non_exhaustive] (check.rs:15-18). Строится только в check_member. pattern_files читает только gate/rules.rs, макрос берёт лишь verdict.errors. Литералов и образцов Verdict в дереве нет. У внешнего потребителя образец без «..» давал E0027 (rustc на пробном файле, круг 1). С #[non_exhaustive] вне крейта не собираются ни литерал, ни такой образец, а следующее поле уже ничего не ломает. В v1.0.0 атрибута не было ни у Verdict, ни у Rule, так что «as Rule did in this release» верно. На копии 392e397 зелёные: cargo check --workspace --all-targets, cargo clippy -p dacc-rules -p dacc-rules-macro -p dacc-cli --all-targets -- -D warnings и cargo test -p dacc-rules --doc (1 passed). Пилот с исходниками снимка (path-зависимости на /home/dev/dacc, RUSTUP_TOOLCHAIN=1.99.1, --offline, CARGO_TARGET_DIR в каталоге ревьюера) — код 0. Проверены cargo check -p angarabase-pgwire-frame (его dacc_rules_macro::check_crate!() зовёт check_member при сборке) и cargo check крейта реестра пилота (dacc-scan, dacc-work, dacc-knowledge, dacc-rules). Пилот dacc_rules::Verdict не использует: Verdict в xtask — свой тип."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Анти-вакуум: порчи на копиях обоих снимков."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "392e397, --no-fail-fast, ни одной ошибки компиляции, неиспользуемое гасилось через let _ =. (а) Включающий по paths: an_include_counts_the_files_the_rule_scans_not_the_files_it_matches и an_include_swallowed_by_an_exclusion_is_refused. (б) Исключение по scanned: an_exclusion_counts_the_files_it_removes_from_the_scope, an_exclusion_that_excludes_nothing_is_refused и an_include_swallowed…. (в) Без applies в области и в тестовых путях: a_member_the_rule_does_not_reach_counts_zero_everywhere и a_pattern_is_counted_over_the_members_the_rule_names. Разведённые порчи — в находке о членах. (г) Без цикла тестовых путей: шесть тестов, среди них a_test_path_of_a_rule_without_a_scope_is_counted и the_gate_judges_a_file_by_the_test_paths_of_the_rule. (д) Без пропуска правил, пустых целиком: 13 тестов. (е) empty без empty_patterns: девять тестов rule_pattern_empty. (ж) check.rs без «|| !rule.tests.is_empty()»: a_test_path_of_a_rule_without_a_scope_is_counted и the_gate_judges_a_file…. Порча ведёт к ложному отказу живого тестового пути, и теперь её ловит и тест этой работы. Порчи координатора повторены: applies тестовых путей, дедупликация и ветка PATTERNS — краснеют, как он сказал (см. первую находку). Копия после порч сверена по hash-object. Круг 1 на 62d94641 дал то же для семи порч."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Сборка, форма, документация и что не проверено."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "cargo build --locked -p dacc-cli в /home/dev/dacc собирается. На копии 392e397 cargo fmt --all --check — 0. На копии с git init emit all, changelog и rules --check: «AGENTS.md is fresh», «CHANGELOG.md is fresh», «rule projections are fresh». CHANGELOG порождён из записи upgrade. Целевые тесты зелёные: dacc-rules lib 161, tests dacc-rules, unit бинарника gate::rules и hint (13), rule_pattern_empty (11) и остальные семь интеграционных целей. Абзац s-rules-entry.md:253-257 описывает проверку по шаблону верно. Не проверено: полный прогон workspace; восемь порч автора из круга 1; совместимость прежнего инструмента с проекцией (формат dacc.rules правка не меняет); цена счёта против кода до правки."
                ),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 2),
);
