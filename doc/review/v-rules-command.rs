use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-rules-command",
    title: NonEmptyStr::new("Ревью команды cargo dacc rules и рефакторинга шага rules калитки"),
    angle: NonEmptyStr::new(
        "Шесть вопросов по существу: (1) семантика шага rules сохранена дословно — ruling/judge_tree vs старый impl Gate::rules; (2) Freshness::NoSubject не вводит молчаливого пропуска там, где прежде был отказ; (3) команда печатает полный перечень без обрезки и выходит ненулевым кодом при нарушениях, JSON-схема совпадает с прочими; (4) изменения debt_capacity.rs и verdict.rs — чистый перенос без смены поведения; (5) записи реестра s-rules-entry.md и u-1-1-0-rules-command.rs согласованы с кодом; (6) anti-vacuum: тесты действительно ловят нарушения — пробой показано."
    ),
    work: crate::work::w_rules_command,
    reviewer: Reviewer::Profile(crate::admission::a_claude_sonnet),
    reviewed: Reviewed::Commit(CommitSha::new("f305c1352014a4377e72f8c1cb30bbf93252f704")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Семантика шага rules калитки сохранена дословно: ruling() — точная выборка тела старого impl Gate::rules() (ef8b8e4), все условия шага воспроизведены в том же порядке и без отклонений."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Прямое сравнение ef8b8e4:gate/rules.rs с новым: (1) within_capacity() — та же логика, что старый self.debt_capacity(), вызывается первым до проверки файлов; (2) проверка rules_path.is_file() и declared-блок (пустой каталог без .rs-файлов не объявляет) идентичны; (3) проверка snapshot.is_file() идентична; (4) read/parse rules и snapshot — те же вызовы; (5) packaged_marker — та же функция; (6) judge() — та же функция с тем же телом, добавлено только поле graph в Judgement (additive). Judgement::errors() = старый инлайн (listing → extend → sort → dedup). Judgement::refusal() = старый match на judgement.empty/errors.len() дословно. Gate::rules теперь тонкая обёртка над ruling(): Ruling::NotRun → println+skipped (=старый skip-путь), Ruling::Judged → errors/refusal (=старый основной путь)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Freshness::NoSubject — не молчаливый пропуск: граница совпадает со старым «файла нет» → skip, а все случаи «файл есть и устарел» по-прежнему дают Err(Fail)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "workspace_fresh: нет файла → Ok(NoSubject), файл устарел → Err(WORKSPACE_STALE), свежий → Ok(Fresh). В Gate::workspace settle() обрабатывает NoSubject как println+skipped — то же, что старый if !path.is_file() {...; return Ok(())}. В judge_tree используется `workspace_fresh()?;` (с точкой с запятой): Ok(any Freshness) раскрывается и отбрасывается, Err(Fail) распространяется через ?. Итог «not run» для команды приходит не отсюда, а из ruling(), где !snapshot.is_file() → Ok(Ruling::NotRun). Проверил: при устаревшем снимке judge_tree возвращает Err (код workspace-stale), а при отсутствующем — ruling() замечает !snapshot.is_file() и возвращает NotRun. projections_fresh: аналогично — has_records проверяет next().is_some() (не только .rs-файлы), та же эвристика, что в старом rules_projections."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Команда печатает полный перечень без обрезки, выходит кодом 1 при нарушениях; JSON-схема dacc-rules совпадает со спецификацией и с контрактом прочих команд."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "outcome::data() хранит данные в thread-local sink — ничего не печатает сам; main печатает dacc-outcome только при --format json. Человекочитаемый вывод огражден блоками if !json. judged_tree выводит все нарушения из listing() (не из errors()) — усечения нет. exit_code: 0 (violations==0), 1 (violations>0 или stale/marker/capacity), 2 (usage, version-drift). JSON-схема dacc-rules: schema, ok, checked, skipped, members_checked, violations, members[]{member,violations,lines[]}, graph_rules, note — соответствует s-rules-entry.md §6. Внешний dacc-outcome (schema, command, ok, verdict, code, reason, fix, next, changed, data) — стандартная форма: тест help_lists_every_dispatched_command_from_the_same_table включает \"rules\" в DISPATCHED. Тест a_clean_tree_answers_json_with_the_counts и the_json_lists_all_violations_per_member верифицируют схему и значения полей по члену."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Изменения gate/debt_capacity.rs и gate/verdict.rs — чистый структурный перенос, поведения шага калитки не меняют."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "debt_capacity.rs: impl Gate { pub(super) fn debt_capacity(&self) } превращён в pub(super) fn within_capacity(tree, config). Тело идентично — та же ветка на config.debt_capacity, тот же known_debt, тот же excess, тот же Fail с DEBT_OVER_CAPACITY. Существующие тесты the_capacity_is_an_inclusive_ceiling и the_status_line_names_the_count_and_the_capacity не затронуты. verdict.rs: единственное изменение — pub(super) struct Fail { pub(super) step/refusal/exit_code } → pub(crate) struct Fail { pub(crate) ... }. Расширение видимости необходимо: access/rules.rs конструирует Fail напрямую (return Err(Fail { ... }) из run() и refuse()). Методы text(), fix_line(), json() остались pub(super). Тесты verdict_renders_prose_and_json_fields и fail_renders_step_and_code не изменены и зелёные."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Записи реестра s-rules-entry.md и u-1-1-0-rules-command.rs точно описывают то, что делает код, и согласованы между собой и с соседними записями по форме."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "s-rules-entry.md §6: называет judge_tree (workspace_fresh + projections_fresh + ruling), все коды отказа (workspace-stale, workspace-not-read, rules-stale, debt-over-capacity, packaged-marker-in-tree, rule-scope-empty, step-failed), случай «не выполнен» (RULES OK (not run)), поля JSON-схемы dacc-rules, поведение graph_rules — всё совпадает с кодом access/rules.rs и gate/rules.rs. u-1-1-0-rules-command.rs: форма upgrade! со from/to/subject/how совпадает с соседями (u-0-4-0-*.rs и другими); subject описывает команду и общие функции с калиткой; how описывает миграцию CI-скрипта от status --format json (с обрезкой «and N more» и exit 0) к rules с полным перечнем и exit 1; упомянуто, что меры графа остаются в сборке реестра. Противоречий с кодом нет."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Anti-vacuum: тесты действительно ловят нарушения — пробой показано."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Зонд: временно заменил возврат Judgement::errors() на vec![] (gate/rules.rs:259 в снимке). Запуск cargo test -p dacc-cli every_violation_is_listed_by_member_without_truncation: тест упал — assertion left:0 != right:1 на run.code. Вывод при этом правильно показывал нарушения через listing() (alpha: 3 violations — src/big1.rs: r-file-size: 7 production lines, limit 5; и т.д.; beta: 1 violation), но код выхода 0 вместо 1, поскольку errors().len()==0 → ветка passed += 1. Правило: FileLines { limit:5, test_limit:10 }, файл BIG — 7 production-строк (1 комментарий + 6 fn, ни одного cfg(test)). Зонд снят, git status показывает те же 16 файлов. Тест an_empty_rule_scope_is_refused_with_its_code дополнительно верифицирует empty-scope через scope `src/qeury/**` (опечатка) — ловит code:rule-scope-empty у рабочего пространства."
                ),
            },
        },
    ],
    authors: nonempty_str!["Claude Sonnet"],
    decided_at: dacc_core::date!(2026, 10, 28),
);
