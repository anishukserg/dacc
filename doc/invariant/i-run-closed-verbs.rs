use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-run-closed-verbs",
    specification: crate::rfc::rfc_2026_004,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "новая ветка раннера могла принять глагол вне списка — любую подкоманду cargo, цепочку или флаг на месте глагола, — дать глаголу nextest подкоманду, кроме run, или пропустить аргумент nextest, что подменяет его конфигурацию, собранные бинари или оболочку теста, либо запустить cargo с выводом мимо журнала, и прогон выглядел бы правдоподобно, оставив агента без полного вывода"
        ),
        tests: nonempty![crate::anchor::run_closed_verbs_enforced],
    }),
    statement: NonEmptyStr::new(
        "Раннер запускает только глаголы cargo из закрытого списка и всегда сохраняет полный журнал; прогон не заменяет калитку."
    ),
    rationale: "Глагол выбирает одна функция verb_of: она сверяет слово со списком VERBS — test, clippy, check, build, doc, nextest — и не знает «всего остального»; любое другое слово, в том числе run и publish, отказывает кодом run-verb-refused до запуска. Шестой глагол — не вход в nextest, а одна команда: слова cargo ему даёт функция leading, это всегда nextest run --cargo-message-format=json, а слово пользователя после глагола — фильтр имён тестов, поэтому ни list, ни archive, ни self раннер не запускает; без установленного cargo-nextest он отказывает кодом run-nextest-missing, тоже до запуска. Cargo запускает одна функция run: журнал каталога сборки открывается до запуска, а stdout и stderr процесса идут в один и тот же файл, так что вывод не теряется даже у процесса, убитого сигналом; digest потом читает этот журнал, а не поток. Раннер не зовёт реестр и журнал работ и отказывает аргументам --fix и --open, которые правили бы исходники дерева, в том числе крейт реестра, или запускали бы программу вне прогона, а у nextest ещё --config-file и --tool-config-file (конфигурация вне дерева, чьи скрипты запускают программы), --archive-file, --binaries-metadata и --cargo-metadata (бинари, собранные не из дерева этим прогоном), --debugger и --tracer (чужая программа вокруг теста) и --cargo-message-format (формат сборки задаёт раннер), поэтому его прогон не оставляет следов, которые калитка принимала бы за доказательство. Обход опробован тестом run-closed-verbs-enforced: перечень посторонних подкоманд и форм, ни одна из которых не доходит до cargo, и каждый из шести глаголов с полным журналом обоих потоков и без записей в реестр, у nextest со вторым словом run.",
    enforced_by: &[
        crate::anchor::run_verbs_closed_list,
        crate::anchor::run_keeps_the_full_log,
    ],
    tests: &[crate::anchor::run_closed_verbs_enforced],
);
