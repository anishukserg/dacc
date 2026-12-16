use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-upgrade-earlier-commits",
    title: NonEmptyStr::new("Круг 1 по af5fd7d: посадка, право loosen и подпись названы верно, тексты 1.1.0 не тронуты, проекции свежи; открыта P2 — безусловное «Do not rewrite history» неверно для неотправленного коммита и при loosen_requires_signature, и три P3; круг 2 по b6d8b86"),
    angle: NonEmptyStr::new("Сверка абзаца how в doc/upgrade/u-1-2-0-quality-files.rs:11 против исхода doc/work/w-upgrade-earlier-commits.rs и кода. Посадка: crates/dacc-cli/src/land_rights.rs:140-200 (verify) судит приземляемый коммит и все коммиты с трейлером работы, слияния тоже (work_range.rs:33-48, rev-list --grep от родителя приземления), каждый против родителя (loosening.rs:172-177, настройка — из дерева самого коммита); отказ loosen-denied (land_rights.rs:170-180) называет профиль, причину и объединение ручек без коммита; подпись — git verify-commit на каждом ослабляющем коммите, только при loosen_requires_signature (land_rights.rs:184-198). Ручки защищённых файлов — loosening/quality.rs:92-131. Проверено, что push-check судит неотправленные коммиты сообщением (push_check.rs:254-259 -> message.rs:360 loosening::problem, порог LOOSENING_SINCE 1.0.0, version.rs:188). how — 863 байта из 900; CHANGELOG.md тронут только в блоке 1.2, emit all --check — fresh. Круг 2 по b6d8b86 сверил how u-1-2-0-quality-files (889 байт из 900) и how u-1-2-0-lint-debt против push_check.rs:254-259, message.rs:360, land_rights.rs:140-200, work_range.rs:33-48 и loosening.rs:262 (lint_debt::knobs в общем наборе ручек), сокращения ранних фраз смысла не потеряли, CHANGELOG.md тронут только в блоке 1.2.0, emit all --check — fresh. Остаток P3 закрыт d2f6fb4, сверка дирижёра по решению владельца 2026-12-16 (Б)."),
    work: crate::work::w_upgrade_earlier_commits,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("d2f6fb449da0d21fae313701d5356982c4edc2bf")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] doc/upgrade/u-1-2-0-quality-files.rs:11, последняя фраза how «Do not rewrite history» — безусловный запрет, а исход говорит «переписывать историю не требуется», и запрет неверен в двух случаях. (1) Неотправленный коммит, сделанный до 1.2, который правил защищённый файл без трейлера Dacc-Loosen: push-check судит каждый неотправленный коммит сообщением (crates/dacc-cli/src/push_check.rs:254-259 -> message.rs:360 loosening::problem; порог version.rs:188 — 1.0.0, коммит 1.1 судится) и отказывает loosening-unstated; снять отказ можно только трейлером в этом коммите, то есть переписав ещё не отправленную историю. (2) При loosen_requires_signature посадка требует git verify-commit на каждом ослабляющем коммите работы, ранние включительно (land_rights.rs:184-198); неподписанный коммит до 1.2 даёт loosen-unsigned, и подписать его можно только переписав историю. Проект, который следует тексту, остаётся без выхода. Исправить: вместо запрета — «pushed history needs no rewriting; a commit not yet pushed takes a Dacc-Loosen trailer before push-check» и для подписи — что ранний коммит тоже должен быть подписан. Предел 900 байт (осталось 37): часть абзаца перенести в subject или сократить перечисление."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта b6d8b86: запрет заменён условием «Pushed history needs no rewriting; an unpushed commit that turns a knob takes a Dacc-Loosen trailer before push-check, and with loosen_requires_signature every such commit of the work, an early one too, must be signed» — верно по push_check.rs:254-259, message.rs:360 и land_rights.rs:184-198; остаток про отправленный неподписанный коммит вынесен отдельной P3; сверено кругом 2."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3] doc/upgrade/u-1-2-0-quality-files.rs:11, «if one created, deleted, renamed or edited a protected file (by name, quality_files or a lints table)». Самый частый случай для коммита до 1.2 — новый манифест пакета без таблицы линтов (ручка `lints table missing`, crates/dacc-cli/src/loosening/quality.rs:126): это не правка защищённого файла, и проект, добавивший крейт, решит, что абзац не про него. А quality_files к коммиту до 1.2 не применится: настройка читается из дерева самого коммита (loosening.rs:176), где ключа ещё нет. Исправить: «if one turns a knob listed above» вместо перечисления — короче и точнее."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта b6d8b86: перечисление заменено на «a commit that turns a knob listed above»; сверено кругом 2."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3] doc/upgrade/u-1-2-0-quality-files.rs:11, «every commit of the work». Судятся все коммиты с трейлером Dacc-Work работы (crates/dacc-cli/src/work_range.rs:37-48), включая плановые: в заявке i-upgrade-earlier-commits виновником был плановый коммит 118483a. Отказ loosen-denied называет ручки, но не коммит (land_rights.rs:170-180). Исправить, если хватит байтов: «every commit with its Dacc-Work trailer, planning ones too; find it with git log --grep \"Dacc-Work: <w-slug>\"». Там же: проекту без держателя loosen текст не говорит, что право сначала выдаётся записью admission!."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Принято без правки решением дирижёра: выдача права loosen записью admission! — общий механизм dacc, описан в руководстве; предел how 900 байт не вмещает пояснение."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Вне исхода работы, для заявки: ручка роста долга линтов (crates/dacc-cli/src/loosening/lint_debt.rs, новая в 1.2) тоже судит ранние коммиты работы при посадке и неотправленные при push-check, а doc/upgrade/u-1-2-0-lint-debt.rs об этом молчит — тот же отказ без объяснения. Стиль: соседние фразы записи пишут версию «1.2.0», абзац — «1.2»."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта b6d8b86: how u-1-2-0-lint-debt дополнен «judged like the files of u-1-2-0-quality-files: by every commit of the work at landing, by unpushed commits at push-check» — верно, lint_debt::knobs входит в общий набор ручек (loosening.rs:262); абзац quality-files пишет «1.2.0»; сверено кругом 2."),
            },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2, doc/upgrade/u-1-2-0-quality-files.rs:11 (b6d8b86): «Pushed history needs no rewriting» стоит без условия, а при loosen_requires_signature посадка требует git verify-commit на каждом ослабляющем коммите работы, отправленные включительно (land_rights.rs:184-198); отправленный неподписанный коммит до 1.2.0 с ручкой даёт loosen-unsigned, и выход — только переписать отправленную историю. Кроме того, «every such commit» грамматически отсылает к «an unpushed commit», что сужает требование подписи до неотправленных. Исправить в пределах 900 байт (осталось 11): «Pushed history needs no rewriting unless loosen_requires_signature is set: then every commit of the work that turns a knob, an early one too, must be signed», а фразу о трейлере для неотправленного оставить отдельно."),
            state: FindingState::Resolved {
                note: NonEmptyStr::new("Закрыта d2f6fb4: перепись отправленной истории — только при loosen_requires_signature, где подписан должен быть каждый ослабляющий коммит работы; трейлер неотправленного коммита — отдельной фразой. Сверено дирижёром."),
            },
        },
    ],
    authors: nonempty_str!["Claude Opus"],
    decided_at: dacc_core::date!(2026, 12, 16),
);
