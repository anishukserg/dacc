use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-harness-named-silent",
    title: NonEmptyStr::new("Названная в harness_false_targets цель, молчащая на --list, калиткой не запускается"),
    violated: NonEmptyStr::new(
        "Вердикт шага тестов — вердикт тестов проверяемого дерева (решения 4 и 74): цель harness = false, названная владельцем дерева в ключе harness_false_targets, но на `--list --format terse` молча возвращающаяся, nextest читает как бинарь без тестов и не запускает, поэтому упавшая как тест она даёт зелёный шаг. Имя в ключе — слово владельца дерева, что цель отвечает на --list: калитка отвечает ли она, не проверяет (шаг тестов отказывает до запуска только цель без имени, имя без цели и запись harness = false вне таблицы цели)"
    );
    status: LimitationStatus::Accepted(NonEmptyStr::new(
        "Работа w-nextest-harness-silent, решение дирижёра 2026-12-22 п. 7: отказ по самому признаку harness = false закрывает молчащую цель, о которой владелец не знал; отвечает ли цель на опрос, заранее не видно ни из манифеста, ни из cargo metadata, а опрос бинаря — работа nextest, которую калитка не повторяет. Граница названа: молчащую названную цель ловит только пол tests_floor, и только если её тесты уже входили в число (иначе число не меняется); добавление имени в ключ — ручка ослабления (Dacc-Loosen), так что цель попадает в ключ осознанно и видимо в истории. Тест gate_nextest_targets::a_named_target_that_answers_list_silently_is_not_run_known_limitation фиксирует границу."
    ))
);
