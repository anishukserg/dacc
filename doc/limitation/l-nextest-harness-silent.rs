use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-nextest-harness-silent",
    title: NonEmptyStr::new("Цель harness = false, молча отвечающая на --list, калиткой не запускается"),
    violated: NonEmptyStr::new(
        "Вердикт шага тестов — вердикт тестов проверяемого дерева (решения 4 и 74): цель с собственным main, которая на `--list --format terse` молча возвращается, nextest читает как бинарь без тестов и не запускает вовсе, поэтому упавшая как тест она даёт зелёный шаг; цель, чей main при опросе печатает строку не в протоколе libtest или выходит с кодом, отказывает громко. Такому продукту нужен gate_command или протокол --list (libtest-mimic и criterion его умеют; criterion проверен на бенче engine-wal у пилота A)."
    );
    status: LimitationStatus::Resolved(crate::work::w_nextest_harness_silent)
);
