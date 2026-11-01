use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-toolchain-1-99-1",
    title: NonEmptyStr::new("Независимое ревью перехода тулчейна и минимальной версии на 1.99.1"),
    angle: NonEmptyStr::new(
        "Три прохода: снимки 56b901b, 638e6ca и d910fcf (родитель b5a2e86); находки ниже — на d910fcf. Каждый вопрос — запуском на копии снимка (git archive, CARGO_TARGET_DIR в каталоге ревьюера) или по строке кода. (1) Дерево совпадает со снимком. (2) rust-version и пин парные, cargo на 1.99.0 отказывает. (3) Что задаёт тулчейн проекта-пробы и яруса msrv — порча версии и удаление rust-toolchain.toml пробы. (4) Доходит ли полный ярус до cargo +1.99.1. (5) Число атак против doctest_floor. (6) Тесты, fmt и clippy, в том числе весь dacc-cli при каталоге сборки вне дерева и база b5a2e86 в тех же условиях. (7) Честность записей: радиус, upgrade!, CHANGELOG, DACC.md против решения 58; следование записи потребителем с настоящей калиткой. (8) Привязки к 1.83, 1.83.0, 1.99.0 и 1.99; константность из комментариев по rust-src nightly и компиляцией."
    ),
    work: crate::work::w_toolchain_1_99_1,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("d910fcfe45747d0a6033b24c7cb19b0bb19f0bf2")),
    findings: &[
        Finding {
            text: NonEmptyStr::new(
                "Рабочее дерево worktree совпадает со снимком d910fcf."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "git status --short — 14 путей из git diff --stat b5a2e86 d910fcf; git diff d910fcf по отслеживаемым путям — 0 строк; четыре неотслеживаемых записи (review, slice, upgrade, work) побайтно равны git show d910fcf:<путь>; копия git archive d910fcf равна worktree (diff -r без target и .git) и после всех порч возвращена к снимку (diff -r)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Cargo.toml:8 (rust-version 1.99.1) и rust-toolchain.toml:6 (channel 1.99.1) — парное изменение, и пин нельзя было оставить на 1.99.0."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Копия d910fcf. cargo +1.99.0 check -p dacc-core --locked — rc 101, «dacc-core@1.0.0 requires rustc 1.99.1». На 638e6ca так же workspace --all-targets — «demo-product@1.0.0 requires rustc 1.99.1». cargo metadata: у всех 14 пакетов rust_version 1.99.1. Ограничение решения 58 «rust-version не выше rust-toolchain.toml» (doc/adr/adr-2026-058.rs:39) соблюдено. CI читает обе версии из файлов (.github/workflows/gate.yml:41-45)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Тулчейн проекта-пробы и яруса msrv задаёт одна версия probe_rust!() (crates/dacc-cli/tests/common/mod.rs:237-243). Она входит в Cargo.toml пробы (common/mod.rs:255-260), в её rust-toolchain.toml (common/mod.rs:262-265) и в ожидание work_commands.rs:52."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Порча на копии d910fcf, каталог сборки внутри копии: common/mod.rs:239 — «1.83». start_land_drop_and_close_write_events_and_commit_them — FAILED, «error: toolchain '1.83-x86_64-unknown-linux-gnu' is not installed», «GATE FAIL: cargo fmt --check». Теперь проба закрепляет и тулчейн разработки, поэтому отказ приходит раньше. На 56b901b и 638e6ca литерал «1.83» в Cargo.toml пробы давал «toolchain '1.83.0…' is not installed» на cargo +1.83.0. Возврат — тест ok. rustup toolchain list без 1.83 до и после: калитка ставит RUSTUP_AUTO_INSTALL=0 (crates/dacc-cli/src/gate/runner.rs:20)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "У фикстур crates/dacc-cli/tests/gate.rs:228 и tool_version.rs:38 прежний rust-version «1.83» (как на b5a2e86); 1.99.1 им не нужна. Проба закрепляет свой тулчейн файлом и в tool_version: тот пишет файлы пробы и затем переписывает только Cargo.toml (tool_version.rs:28-39)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "git diff b5a2e86 d910fcf этих двух файлов не содержит. На копии d910fcf с каталогом сборки внутри: gate 19/19, tool_version 2/2, work_commands 5/5. a_project_command_replaces_fmt_clippy_and_test_but_attacks_still_run зовёт gate без --full и отказывает на attacks до яруса msrv (gate.rs:259-262, sequence.rs:132)."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "rust-toolchain.toml в пробе не ломает сценарии: ни один тест не опирается на число или порядок файлов пробы, а ярус msrv по-прежнему идёт на rustc 1.99.1."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Все 15 мест minimal_crate_files обходят массив целиком или ищут по имени: recheck_support/mod.rs:114-118 — find по «Cargo.lock»; индексов нет. gate_target.rs:75 копирует все ls-files, и пин уезжает вместе с деревом. work_commands.rs:46 и :207 проверяют только присутствие или отсутствие journal.toml. Запуск всего dacc-cli на worktree d910fcf (каталог сборки вне дерева) дал 885 passed и 1 failed, отказ к пробе не относится — см. находку о каталоге сборки. Бинари с пробой — все зелёные: gate 19/19, tool_version 2/2, work_commands 5/5, loosen_right 17/17, derived_autoemit 11/11, gate_target 1/1, land_commit 1/1, gate_attack_log 6/6, worktree 2/2, work_claims 8/8, executor_autodetect 7/7, red_before 7/7, gate_export_lock 2/2, gate_landing_recheck 11/11, admission_bootstrap 8/8, defect_origin 3/3, json_outcome 11/11, output_contract 9/9, request_origin 2/2, slice_commands 4/4, work_land_proofs 3/3. Случай work land на копии сохранён порчей утверждения. .rustc_info.json каталогов gate-land-msrv, -msrv-probe и -msrv-attacks — «rustc 1.99.1 (58cf8f9c3 2026-10-13)», журнал — msrv = «1.99.1», rust-toolchain.toml пробы — channel «1.99.1»."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Полный ярус на пробе доходит до cargo +1.99.1; утверждение work_commands.rs:52-53 держится на успехе шагов msrv, а не на имени компилятора."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Verdict.msrv есть только после msrv-check (sequence.rs:145-154), msrv-probe (probe.rs:52-82 — пустым не проходит), msrv-attacks с полом (sequence.rs:161-172) и deny (sequence.rs:177-196); без rust-version — start_fail (sequence.rs:138-142). Строка — разбор rust-version (sequence.rs:135-143, 264-277); ожидание теперь берёт её из PROBE_RUST (common/mod.rs:243). Компилятор подтверждён .rustc_info.json на d910fcf (соседняя находка). Ограничение, не введённое правкой: пока тулчейны разработки и минимальный совпадают, потерю аргумента +<msrv> (sequence.rs:148, 163; probe.rs:59-61) тест не заметит."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Число атак на d910fcf равно doctest_floor (dacc.toml:3, 92)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Копия d910fcf, rustc 1.99.1. RUSTC_BOOTSTRAP=1 cargo test --workspace --doc --no-fail-fast --locked — rc 0. Счёт сценарием по правилам passed_attacks и is_passed_attack (crates/dacc-cli/src/gate/attacks_log.rs:86-143, 196-221) — 92, рассогласованных блоков нет. На 638e6ca на +1.99.0 с --ignore-rust-version — тоже 92. От 638e6ca d910fcf отличается в коде крейтов только комментарием refs.rs."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Тесты, fmt и clippy на d910fcf зелёные."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "Копия d910fcf, каталог сборки внутри копии: gate 19/19, tool_version 2/2, work_commands 5/5. cargo test --locked -p dacc-core -p dacc-scan — 288 passed, 0 failed. cargo fmt --all --check — rc 0. cargo clippy --workspace --all-targets --locked -- -D warnings — rc 0. Весь dacc-cli при каталоге сборки вне дерева — 885 passed и 1 средовой отказ, см. находку о каталоге сборки. Полный набор workspace на d910fcf не гонялся; на 56b901b он дал 1611/1613 с двумя средовыми отказами."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Радиус Contract работы и max_radius Contract среза заявлены верно; CHANGELOG.md совпадает с записью upgrade!."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "BlastRadius::Contract — потребители за границей компиляции (crates/dacc-core/src/radius.rs:11-12). requires_decision (radius.rs:46-48) закрыт origin Decision(adr-2026-058): решение 58 называет смену версии через upgrade! (adr-2026-058.rs:29-30). Contract требует вида different-model к автору и приземляющему (crates/dacc-cli/src/independence.rs:61, 186-240). CHANGELOG.md:573-587 с точностью до переносов строк равен «- `subject`: how» записи u-1-1-0-msrv-1-99-1; cargo dacc status — stale: none."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Круговое обоснование подъёма в u-1-1-0-msrv-1-99-1 и CHANGELOG.md устранено: подъём назван решением проекта, каждое проверяемое утверждение текста верно."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "doc/upgrade/u-1-1-0-msrv-1-99-1.rs:8: «raised from 1.99 to the patch release 1.99.1 as a project decision, the code itself uses nothing that 1.99.1 added». Довода «потому что ярус идёт на 1.99.1» нет. «Raised from 1.99»: на b5a2e86 в Cargo.toml «1.99». «Uses nothing that 1.99.1 added»: на 638e6ca cargo +1.99.0 check --workspace --all-targets --locked --ignore-rust-version — rc 0, атак 92; код крейтов d910fcf отличается только комментарием. «Cargo refuses»: rc 101, см. находку о паре. «--ignore-rust-version снимает отказ»: крейт с зависимостью rust-version 1.99.1 — cargo +1.99.0 check отказывает, с флагом проходит. «Один тулчейн служит разработке, ярусу msrv и проекту-пробе»: rust-toolchain.toml:6, sequence.rs:135-143, common/mod.rs:239."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Шаг потребителя «поднять rust-version до 1.99.1» в записи upgrade! восстановлен, и его обоснование верно."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "doc/upgrade/u-1-1-0-msrv-1-99-1.rs:8 и CHANGELOG.md:583-587: «a project that uses DACC sets rust-version = \"1.99.1\" in its workspace Cargo.toml, because the gate's minimum-version tier checks the project on its own rust-version and refuses it on 1.99.0 once a DACC crate requires 1.99.1». Проверено бинарём cargo-dacc, собранным из копии d910fcf, в каталоге ревьюера. Проект: rust-toolchain.toml channel 1.99.1, path-зависимость с rust-version «1.99.1» вместо крейта DACC 1.1.0. При rust-version «1.99» gate --full даёт «GATE FAIL: cargo +1.99.0 check --all-targets (code 101)» и «dep@1.1.0 requires rustc 1.99.1». При «1.99.1» msrv-check проходит («Finished»), ярус msrv тоже. Дальнейший отказ cargo deny вызван path-зависимостью пробы."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Исход сценариев с проектом-пробой больше не зависит от места каталога сборки: проба закрепляет тулчейн своим rust-toolchain.toml (crates/dacc-cli/tests/common/mod.rs:262-265)."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "worktree d910fcf, CARGO_TARGET_DIR вне дерева, умолчание rustup nightly 1.98.0 (stable 1.96.0). Было на 638e6ca → стало: gate 15/19 → 19/19, tool_version 2/2 → 2/2, work_commands 4/5 → 5/5. Весь cargo test -p dacc-cli — 885 passed, 1 failed: a_claim_of_another_worktree_names_its_owner (status_command.rs:232). Его отказ — усечение строки status до 160 знаков (crates/dacc-cli/src/access/status.rs:31, 39-45): короче путь в каталоге ревьюера не сделать, строка «claimed by …» вышла в 154 знака с «…». Проба тут ни при чём, тот же отказ был на 56b901b. Анти-вакуум на копии d910fcf, каталог сборки вне копии. Без rust-toolchain.toml в minimal_crate_files (массив 6 → 5) gate 15/19: те же четыре теста пола атак, «GATE FAIL: attacks: cargo test --doc (code 101)», «rustc 1.98.0-nightly is not supported … probe@0.1.0 requires rustc 1.99.1». work_commands 4/5 — «GATE FAIL: cargo clippy -D warnings». Возврат — 19/19 и 5/5, копия равна снимку."
                ),
            },
        },
        Finding {
            text: NonEmptyStr::new(
                "Устаревшие комментарии о MSRV 1.83 исправлены; изменены только комментарии, неверных утверждений нет."
            ),
            state: FindingState::Resolved {
                note: NonEmptyStr::new(
                    "git diff b5a2e86 d910fcf по crates/dacc-scan/src/anchors.rs, crates/dacc-core/src/refs.rs и nonempty.rs меняет только строки //! и ///. Проверено по rust-src nightly 1.98.0 и компиляцией. Span::start и end — #[stable(..., since = \"1.88.0\")] (proc_macro/src/lib.rs:667, 673). char::is_whitespace — #[rustc_const_stable(..., since = \"1.87.0\")] (core/src/char/methods.rs:992): на 1.83 не был const, а const fn с ним собирается на 1.96.0, 1.97.1 и 1.99.1. refs.rs:226-227 — «== на ссылках не const fn (на 1.83 и до сих пор)», верно: const fn с a == b на &str не собирается на 1.99.1, 1.97.1 и 1.96.0, E0658 «PartialEq is not yet stable as a const trait»; core/src/str/traits.rs:26 — rustc_const_unstable(const_cmp). Прочие вхождения 1.83, 1.83.0 и 1.99.0 — история или пример формата: журнал, ADR 12/14/25/58 и site/src/decisions, раздел 1.0.0 CHANGELOG, GUIDE.md:28-29, записи w-/s-toolchain-1-99 и u-1-0-0-msrv-1-99, примеры в verdict.rs, attacks.rs, sequence.rs и dacc-journal."
                ),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 11, 1),
);
