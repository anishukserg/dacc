use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-divergence-landing",
    title: NonEmptyStr::new("Четыре круга по 6884c08..c491f3b (три круга Opus и узкая сверка дирижёра): код посадки работы Divergence со снятием ограничения верен, обхода храповика и калитки нет, тупики пути снятия закрыты; все 15 находок закрыты"),
    angle: NonEmptyStr::new("Круг 1 (6884c08, родитель 139b892): накладка событий посадки на журнал полной калитки не ослабляет ни храповик, ни калитку; хук всегда собирает doc по итоговому журналу индекса (gate/sequence.rs:42-44, 257-271, hooks.rs:200-213), накладка пишется только в .git/dacc-gate/land под ExportLock, номер и стадия берутся только своей работы. Опыт на клоне с реальным реестром: Resolved-запись без накладки — E0080, с накладкой check, export и test dacc-doc OK, с Live — LiveYetAWorkLanded до коммита. Разобраны все читатели WORK_STATES (consistency.rs:99-114, 325-406, 427): ни одна норма не получает приговор мягче хука. Круг 2 (76a1df7): находки круга 1 сверены с диффом; пробы элементов вне полей макроса — садятся только const и static с использованием, остальное режут clippy, скан bypass.rs, правило имени файла и сверка класса статуса; чтобы протащить const, нужен умысел. Найдена P2: прощение не привязано к ограничению работы (resolution.rs:216-232, review_binding.rs:256-261). Круг 3 (f5326ef): происхождение берётся из дерева родителя (land_independence.rs:106, 165-170), прощается только путь == record (review_binding.rs:274); мутации M1 (прощать каталог целиком), M1+M2 (вернуть поведение круга 2) и M3 (declared_limitation всегда None): M1 и M1+M2 оставляли набор зелёным (3130 из 3130), M3 краснил e2e. Круг 4, узкая сверка дирижёра по c491f3b: решение вынесено в чистую after_resolution (review_binding.rs); M1 (путь записи заменён на «под doc/limitation/») краснит a_divergence_forgives_only_the_record_of_its_own_limitation, M2 (ограничение всегда есть в Ignored::landing) краснит a_work_without_a_limitation_in_its_origin_has_no_resolution_record; на чистом коде 13 из 13 тестов review_binding; та же M2 в declared_limitation безвредна (путь doc/limitation/.rs не совпадает ни с одной записью). DACC.md:202 и how upgrade согласованы: тем же коммитом снимает только Divergence. Сквозные тесты Local и Crate зелёные (лог дирижёра target/dacc-run/nextest-1797738360487-2824096.log). Находок по кругам: круг 1 — 9 (P2-1, P2-2, P3-1…P3-7), круг 2 — 3 (P2, P3-a, P3-b), находка дирижёра между кругами 1 и 2 — 1, круг 3 — 2 (N1, N2), круг 4 — 0 новых."),
    work: crate::work::w_divergence_landing,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("2cf6a6a8d32217483adff82d7c4f63ab9fc8f195")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1, P2-1. Обещан путь снятия через `work land`, а без обхода хука его нет: DACC.md:202, doc/upgrade/u-1-2-0-divergence-landing.rs:11 (how), порождённые CHANGELOG.md:145 и crates/dacc-cli/upgrade-steps.txt:1071. Коммит с Resolved(w) до посадки w отказывает ResolvedByUnlandedWork (tests/toil_landing_e2e.rs:325), с Live — отказывает полная калитка LiveYetAWorkLanded; значит, `work land` достижим только через --no-verify."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 76a1df7: «work land» убран из пути снятия в DACC.md:202 и how, названо, что снятие садится только `work done <w> -- <запись>`; порождённые CHANGELOG.md и upgrade-steps.txt совпадают, how 639 байт при пределе 900; модульная дока теста называет шаг `work land` моделью проекта без хуков (toil_landing_e2e.rs:20-25). Проверено кругом 2 чтением и сверкой порождённого.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1, P2-2. `work done` одним заходом отказывает, если содержание трогает то, что порождает `regen_command`: work_done.rs:194, regen.rs:136-145, dacc.toml:7. На дереве с Resolved(w) и неприземлённой w реестр не собирается, `export markdown` падает, порождённые файлы (upgrade-steps.txt, site/src) не обновляются, полная калитка падает на shipped_upgrade_steps_are_fresh (doc/lib.rs:264)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 76a1df7: граница названа в DACC.md:202 и в how («содержание, которое порождает regen_command, коммитится заранее при Live»); при сбое regen_command у работы с defect печатается подсказка (Derived.command_failed, regen.rs:103, 141-145; regen_hint, work_done.rs:193-194, 310-312, 320-328), рядом юнит-тест. Проверено кругом 2 чтением.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-1. tests/toil_landing_e2e.rs:20-21: «красный на родителе: без накладки калитка отказывает ResolvedByUnlandedWork» неточно. На родителе тест падает раньше, на landing_with_live_refused (toil_landing_e2e.rs:294), отказывает хук, а не полная калитка."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 76a1df7: причина красноты названа верно (toil_landing_e2e.rs:20-23). Проверено кругом 2 чтением.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-2. Событие closed среза, которое дописывает autoclose под локом (work_done.rs:257), в накладку не входит. Вреда нет: скан утверждает только «закрытый срез без незавершённых работ» (crates/dacc-scan/src/journal.rs:98-110), а итог с closed сворачивает хук."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта документацией 76a1df7: предел накладки назван в доке rehearsal (work_land.rs:119-128). Проверено кругом 2 чтением.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-3. Шаги journal_self, journal_landing, journal_bootstrap, journal_executor и journal_history полной калитки накладки не видят: journal_checks судит коммиты диапазона из git, а не дерево (journal_range.rs:84-93, 124-140). Тезис досье «полная калитка судит и права, и независимость» неверен. Ослабления нет: хук судит итоговые события."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта документацией 76a1df7: пределы накладки названы в work_land.rs:119-128; права и независимость проверяются до калитки, как прежде (work_land.rs:50-53, work_done.rs:213-216). Проверено кругом 2 чтением.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-4. `work land --commit <старый C>` для Defect или Divergence, если started работы закоммичен после C: стадия берётся из журнала рабочего дерева, а накладка ложится на журнал C, где работа Planned; свёртка gate и landed без started не примет, выйдет новый отказ полной калитки. Случай редкий, не воспроизводился."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта документацией 76a1df7: граница названа в work_land.rs:119-128 (отказ, не обход). Проверено кругом 2 чтением.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-5. Дубли в тестах: head_of (toil_landing_e2e.rs:232) — девятая копия done_support::head (done_support/mod.rs:105); limitation (toil_landing_e2e.rs:237) — третья копия рядом с limitation_accepted.rs:17 и limitation_unreadable.rs:15; кластер landing_project/new_project (init_support/mod.rs:354, init_e2e.rs:34)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 76a1df7: head_of удалён; limitation вынесена в common/records.rs:22-32, копии сняты; init_e2e берёт landing_project, проверка Cargo.lock осталась (init_support/mod.rs:354-378). find-dup-defs по crates/dacc-cli: 1694 → 1666 строк, новых кластеров нет. Проверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-6. crates/dacc-scan/src/plan.rs:461: совет ResolvedByUnlandedWork «land the work if it is in flight» не называет путь с записью в том же коммите; тот же текст печатает упавший regen_command в начале успешной посадки со снятием."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 76a1df7: совет дополнен путём `cargo dacc work done <w> -- <record>` (plan.rs:461). Проверено кругом 2 чтением.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1, P3-7. Вне диффа работы: doc/work/w-limitation-status-agreement.rs:11 (outcome) обещает, что ограничение «снимается записью Resolved отдельным коммитом после посадки»; такой путь невозможен (LiveYetAWorkLanded)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Вне диффа работы; правится коммитом работы w-limitation-status-agreement до её посадки.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Находка дирижёра между кругами 1 и 2. Привязка ревью радиуса Crate и выше не прощала запись ограничения, и посадка Divergence со снятием всегда получала review-stale (crates/dacc-cli/src/review_binding.rs, привязка ревью к дереву)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 76a1df7, сужена f5326ef и c491f3b: прощается только запись ограничения собственной работы Divergence. Проверено сквозным тестом работы Divergence радиуса Crate (toil_landing_e2e.rs:318, не вакуумен: мутация M3 круга 3 его краснит) и тестами круга 4.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Круг 2. Прощение не привязано к ограничению, которое объявляет работа: crates/dacc-cli/src/review_binding/resolution.rs:216-232 и review_binding.rs:256-261. Происхождение работы не проверяется, путь проверяется для каждой записи в doc/limitation; работа Defect могла бы снять без ревью любое число записей."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта f5326ef в коде: ограничение берётся из дерева родителя (land_independence.rs:106, 165-170; work_context.rs:121-126, 170), прощается только путь == record (review_binding.rs:274), у Defect landing: None (review_binding.rs:174). Круг 3 подтвердил чтением; защита тестом — N1, закрыта c491f3b.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2, P3-a. Прощаются и комментарии в записи (strip_comments в record_fields), а DACC.md:202 и how говорили «any other change of the record does». Граница с const и другими элементами вне полей макроса."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта f5326ef: в resolution.rs:1-25, DACC.md:202 и how названо, что сравнивается (поля макроса, кроме status, и форма статуса Live → Resolved(w)). Граница с const вне полей принята границей: протаскивание требует умысла (решение владельца 2026-12-15); тексты называют, что сравнивается. Проверено кругом 3; how 795 байт, CHANGELOG.md и upgrade-steps.txt:1071 совпадают.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2, P3-b. Честный случай из реестра (Live без секции status и без импорта LimitationStatus, как doc/limitation/l-status-read-from-text.rs) не покрыт тестами: facade_limitation даёт обеим версиям один use и явный Live (gap_support/mod.rs:10-16)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта f5326ef: юнит-тест an_honest_resolution_is_forgiven (resolution.rs) и e2e a_divergence_work_of_radius_crate_lands_with_its_review_of_the_content_commit (toil_landing_e2e.rs:318). Проверено кругом 3, мутация M3 краснит e2e.") },
        },
        Finding {
            text: NonEmptyStr::new("[P2] Круг 3, N1. Решающие точки P2 круга 2 не защищены тестом: отображение None → landing: None в Ignored::landing (review_binding.rs:174) и сравнение *path != record в differing_paths (review_binding.rs:274). Мутации M1 и M1+M2 (полный возврат поведения круга 2) оставляли весь набор зелёным, 3130 из 3130."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта c491f3b: решение вынесено в чистую after_resolution (review_binding.rs), тесты краснеют при прощении всего каталога limitation и при записи у работы без ограничения. Круг 4: M1 краснит a_divergence_forgives_only_the_record_of_its_own_limitation, M2 краснит a_work_without_a_limitation_in_its_origin_has_no_resolution_record; на чистом коде 13 из 13 тестов review_binding.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 3, N2. DACC.md:202 противоречит сам себе: «only path» с «(or a Defect work)» в начале абзаца, а в конце Defect снимает ограничение отдельным коммитом после посадки; поле what в doc/upgrade/u-1-2-0-divergence-landing.rs говорило, что работа Divergence или Defect садится в коммите со снятием, хотя для Defect радиуса Crate с ревью это даёт review-stale."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта c491f3b: DACC.md:202 и upgrade (what, how) согласованы: в одном коммите со снятием садится только Divergence, Defect садится с Live, её Resolved идёт отдельным коммитом; порождённые CHANGELOG.md и crates/dacc-cli/upgrade-steps.txt обновлены. Проверено кругом 4 сверкой дирижёра.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Посадка c491f3b отказана проверкой red-before (red-before-not-run): помощники сквозного теста перенесены в существующие модули без тестов (tests/init_support/mod.rs, tests/common/mod.rs, tests/common/records.rs), а красный прогон на родителе 139b892 накладывает только новые тестовые файлы и файлы с тестами (crates/dacc-cli/src/red_range.rs:151-195) — toil_landing_e2e на родителе не собирался."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 2cf6a6a (только тесты): прежние модули поддержки возвращены к виду 139b892 (git diff пуст), новые помощники — в новых tests/landing_support, outcome_support, limitation_support, gap_support без копий; дубли как у c491f3b. Сверено дирижёром: с c491f3b в src нет изменений; на worktree 139b892 с наложением по правилу files/overlay пять бинарей собираются, сквозной тест падает прогоном (LiveYetAWorkLanded в хуке вместо отказа калитки).") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 20),
);
