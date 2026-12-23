use dacc_core::{nonempty_str, NonEmptyStr};
use dacc_knowledge::{CommitSha, Finding, FindingState, Reviewed, Reviewer};

dacc_knowledge::review!("v-mutants-in-diff",
    title: NonEmptyStr::new("Два круга по 98542c3 с патчем владельца и по 1d23712 с патчем владельца: потолок шага mutdiff снижен до 80 мутантов с расчётом петель, окно базы в 24 часа и значение --in-diff закреплены тестами, результат дифа вынесен в подкаталог diff, расчёт ночи в README; находки закрыты"),
    angle: NonEmptyStr::new("Круг 1 по 98542c3 и owner-3.patch: НЕ ГОДНО, одна P2 и шесть P3 (review-mutants). Круг 2 по 1d23712 и owner-4.patch: ГОДНО С ЗАМЕЧАНИЯМИ, две новые P3 (review-mutants-r2). Проверено: мутации исполнителя mut-1..3 и fmut-1..8 убиты, мутации окна 28 и 22 часа, подмена значения --in-diff и снятие защит git в команде диффа валят именно новые тесты; проба `gate --nightly` — шаг mutdiff прошёл, результат лёг в nightly-mutants/diff, последняя строка с числами есть; режим шарда тот же — 9 наборов аргументов на 3 кода cargo, 27 входов, stdout, stderr, код и argv совпали; потолок `<max>` = 80 и расчёт ночи пересчитаны (девять петель укладываются в 21 600 с, десять нет; обычная ночь 5,1-5,6 ч, худшая 9,8 ч); дубли не выросли (find-dup-defs 77 ERROR и 385 WARNING, cargo dupes 214 и 89 групп до и после)."),
    work: crate::work::w_mutants_in_diff,
    reviewer: Reviewer::Profile(crate::admission::a_claude_opus),
    reviewed: Reviewed::Commit(CommitSha::new("a34980b5df775623fd791ad695e6f53e11722155")),
    findings: &[
        Finding {
            text: NonEmptyStr::new("[P2] Круг 1 P2-1. Потолок шага mutdiff (100 мутантов, тайм-аут 21 600 с) не выдерживает петель: README:355-356, dacc.toml:70-76, CHANGELOG.md:15-17. По модели шарда из того же README (885 с на петлю вместо 182 с на пропуск) запас в 3 200 с кончается на пятой петле: 5 петель и 95 пропусков дают 21 919 с; калитка убивает шаг по тайм-ауту, замер ночи потерян."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 1d23712 и owner-4.patch: `<max>` = 80 в dacc.toml, README и CHANGELOG, расчёт с петлями в README (девять петель — 21 091 с, десять — 21 794 с, падение с десятой); пересчитано кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-1. tools/nightly/mutants:142: окно «24 hours ago» тестами не закреплено, мутация на 28 часов выживает (тесты базы дают ту же базу и тот же дифф); ошибка окна на несколько часов пройдёт мимо тестов."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 1d23712: тест с коммитами 50, 25, 23 и 1 час назад, база — коммит 25 часов, файл коммита 23 часов в диффе; мутации 28 и 22 часа убиты (fmut-1, fmut-2); сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-2. Выжившие мутации того же модуля: tools/nightly/mutants:183 и :185 `--in-diff \"$diff\"` → `\"$list\"` (значение у run_argv не сверялось); :152 снятие `--src-prefix`/`--dst-prefix`, `--no-ext-diff`, `--no-color` (скрипт шёл с git-настройками пользователя); снятие `HEAD` — мелочь."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 1d23712 и owner-4.patch: `assert_in_diff` сверяет значение у run_argv, сценарии диффа идут с враждебной git-настройкой (noprefix, external, color.ui=always) и проверкой отсутствия ESC; пять мутаций убиты (fmut-3..7); снятие HEAD оставлено как мелочь; сверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-3. tools/nightly/mutants:66: шаг mutdiff той же ночью уносит результат шарда в `mutants.out.old` (общий `$out`), README:342-343 об этом молчит; `diff-of-the-day.mutants` остаётся от прошлой ночи при пустом диффе."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта частично 1d23712 (дифф пишет в `$out/diff`, список прошлой ночи удаляется, фраза в README), доведена owner-5.patch по находке N-1 круга 2; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-4. README:353-355: ночь целиком не посчитана; сумма обычной ночи (cov, шард, mutdiff, отчёты) и худшей до тайм-аутов в текстах не названа, «уложится ли ночь» не проверить."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 1d23712: расчёт ночи в README (обычная 5,1-5,6 ч, худшая 9,8 ч, сумма тайм-аутов 12,4 ч); пересчитано кругом 2, порядок шагов в той же фразе — N-2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-5. README:254-256: «two nightly steps» устарело, обёрток-шагов три (cov, mutants, mutdiff), тест ждёт 3."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 1d23712: README перечисляет шаги ночи; набор сверен с ярусами в dacc.toml кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 1 P3-6. tools/nightly/mutants:142: база — по дате коммитчика; перемотка ветки в master без rebase через сутки и пропущенная ночь теряют свой день. Устройство взято из решения владельца."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Устройство не менялось (решение владельца); 1d23712 добавил в README две фразы: шагу нужно git-дерево с историей, ночь, которая не прошла, свой день не мутирует; проверено кругом 2.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N-1. tools/nightly/mutants:163-166 и :174-177: на выходах «diff of the day is empty» и «has no mutants» результат мутаций прошлой ночи `diff/mutants.out` остаётся, ничем не помечен как устаревший; решение дирижёра о файлах прошлой ночи выполнено для списка, не для результата."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта owner-5.patch: `rm -rf \"$out/mutants.out\"` после `out=\"$out/diff\"`, проверки в тестах, мутация fmut-8 убита; сверено дирижёром.") },
        },
        Finding {
            text: NonEmptyStr::new("[P3] Круг 2 N-2. README:370-371: порядок ночных шагов назван неверно — по dacc.toml:61 ночью идут cov, mutants, dupes_report, dup_defs_report, mutdiff, отчёты до mutdiff, а не после; порядок влияет на то, что потеряется при падении шага."),
            state: FindingState::Resolved { note: NonEmptyStr::new("Закрыта 2a22eef: порядок в README назван по dacc.toml; сверено дирижёром.") },
        },
    ],
    authors: nonempty_str!["Claude Sonnet"],
    decided_at: dacc_core::date!(2026, 12, 23),
);
