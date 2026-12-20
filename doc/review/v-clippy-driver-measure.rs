use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-clippy-driver-measure",
    title: NonEmptyStr::new("Два круга по ce856f4..0c844b0e411c9353087047a3b3d3fc10a2635743: замер законен (максимум медиан отношений 1,31 < 1,5), обёртка clippy-driver включена; P2 (мутации) закрыта 12db27f, P3 закрыты или приняты с записью"),
    angle: NonEmptyStr::new("Круг 1 (review-clippy-driver.md): замер сверен с правилом исхода, P2-1 и P3-1..P3-6 проверены пробами. Круг 2 (review-clippy-driver-r2.md): проба cargo-mutants на крейте с обёрткой из файла (2 missed и 2 unviable) и с пустой переменной (4 missed); тест nightly_wrappers.rs краснеет без правки скрипта (31 из 31 зелёные с правкой); фикстуры под <worktree>/target; полный nextest 3112 из 3112."),
    work: crate::work::w_clippy_driver_measure,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("0c844b0e411c9353087047a3b3d3fc10a2635743")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] Ночной ярус мутаций (tools/nightly/mutants:77-78): с обёрткой из .cargo/config.toml мутанты «заменить тело» становились unviable (pedantic на уровне deny), а не missed; cargo-mutants копирует дерево вместе с файлом."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 12db27f: tools/nightly/mutants:76-80 задаёт пустой RUSTC_WORKSPACE_WRAPPER. Круг 2: проба на крейте дала 4 missed; тест crates/dacc-cli/tests/nightly_wrappers.rs:91 краснеет без правки скрипта (nightly_wrappers.rs:103).") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Вложенные cargo тестов подхватывают обёртку из дерева, если каталог сборки внутри дерева (crates/dacc-scan/tests/support/registry_build.rs:146,176,182, crates/dacc-rules-macro/tests/support/workspace.rs:31,137,178-186 и др.)."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 12db27f в 8 помощниках (registry_build.rs, workspace.rs, attack_messages.rs, anchor_rerun.rs, derived_indexing.rs, intake_outcomes.rs, typed_discharge.rs, init_support/mod.rs:309): круг 2 — под target/tmp фикстуры dacc-scan, dacc-rules-macro и dacc-derive через обёртку не идут. Остаток — фикстуры dacc-cli — назван в N1 и в абзаце CHANGELOG.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Инструмент собирается из рабочего дерева под обёрткой: нарушение clippy в незакоммиченной правке блокирует `cargo dacc` и хук pre-commit (.githooks/pre-commit:6) для всех работ в дереве."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 12db27f: последствие названо в абзаце CHANGELOG 1.2.0 (CHANGELOG.md:29-42); калитка не обходится, tools/agent для run берёт собранный бинарь.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Операция 3 замера (полный прогон тестов) по построению почти не чувствует обёртку: обёртка стоит времени при компиляции, а не при исполнении тестов, прогон шёл на прогретой сборке; 0,98 — почти нулевой замер."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 12db27f: абзац CHANGELOG 1.2.0 называет 0,98 прогоном на прогретой сборке, который почти не чувствует обёртку; решение держится на остальных отношениях, максимум 1,31 < 1,5.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Общих артефактов у шага clippy калитки (gate/cargo_steps.rs:123) и сборок с обёрткой из .cargo/config.toml нет."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято с записью: шаг clippy калитки (`gate/cargo_steps.rs:123`) и сборки под обёрткой из `.cargo/config.toml` не делят артефактов. `cargo clippy` передаёт абсолютный путь к clippy-driver, а файл — имя `clippy-driver`, поэтому fingerprint разный и clippy в калитке проходит дважды. По прогреву цена мала, принято. Пересмотреть, если шаг clippy станет заметной долей времени калитки.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Абзац CHANGELOG 1.2.0 неточен: «wraps every build», «cold cargo check --workspace» без --all-targets --locked, «ADR-2026-082» вместо «decision 82», рваный перенос строки."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Первые три пункта закрыты 12db27f; перенос строк (N2) закрыт коммитом 0c844b0. Раздел 1.1.0 не тронут.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Будущий риск шагов msrv (gate/sequence.rs:170-197): cargo +{msrv} берёт clippy-driver из тулчейна MSRV через прокси rustup."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Принято с записью: шаги msrv калитки (`gate/sequence.rs:170-197`, `cargo +{msrv} check` и `test --doc`) берут clippy-driver из тулчейна MSRV через прокси rustup. Сейчас `rust-version` равен `channel` (1.99.1), вреда нет. При первом расхождении нужно одно из двух: `RUSTC_WORKSPACE_WRAPPER=\"\"` в шагах msrv либо компонент clippy в тулчейне MSRV. Иначе шаг откажет из-за отсутствующего clippy или незнакомого ключа `clippy.toml`. Условие пересмотра — подъём `channel` выше `rust-version`.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] N1: фраза абзаца CHANGELOG 1.2.0 «and so do the nested cargo of the tests» шире действительного: фикстуры dacc-cli (TempRepo::new в CARGO_TARGET_TMPDIR, crates/dacc-cli/tests/common/mod.rs:97; сборка через tree_command в gate/runner.rs:57-65 или gate_rules.rs:99) идут под обёрткой, когда каталог сборки внутри дерева."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 0c844b0: абзац называет только помощники dacc-scan, dacc-rules-macro и dacc-derive и оговаривает, что фикстуры dacc-cli остаются под обёрткой при каталоге сборки внутри дерева.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] N2: рваный перенос в абзаце CHANGELOG 1.2.0 (CHANGELOG.md:32 — 62 символа, :35 — 120), соседние абзацы держат ширину около 90."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 0c844b0: абзац перебит на строки ширины около 90, раздел 1.1.0 не тронут.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Комментарий подставного cargo (crates/dacc-cli/tests/nightly_support/mod.rs:12-15) не называл новый файл wrapper."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 0c844b0: комментарий называет файл wrapper рядом с argv и target.") },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 20),
);
