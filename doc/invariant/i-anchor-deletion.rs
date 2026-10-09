use dacc_core::{nonempty, NonEmptyStr};
use dacc_knowledge::{Enforced, InvariantStatus};

dacc_knowledge::invariant!("i-anchor-deletion",
    specification: crate::rfc::rfc_2026_001,
    status: InvariantStatus::Enforced(Enforced::Adversarial {
        bypass: NonEmptyStr::new(
            "удалить размеченный код и собрать реестр инкрементально, не перезапуская скан якорей"
        ),
        tests: nonempty![crate::anchor::anchor_rerun_enforced],
    }),
    statement: NonEmptyStr::new(
        "Удалённый размеченный код ломает ссылку на него в том же цикле сборки, а не после чистой сборки."
    ),
    rationale: "Скан якорей объявляет Cargo перезапуск по каждому сканируемому каталогу, а константа COMMIT зависит от HEAD (работа w-anchor-rerun). Обход опробован интеграционным тестом anchor_rerun: реестр-фикстура собирается, размеченный код удаляется, и следующая инкрементальная сборка обязана упасть на пропавшей константе; возврат разметки — позитивный контроль.",
    enforced_by: &[crate::anchor::anchor_rerun_declared],
    tests: &[crate::anchor::anchor_rerun_enforced],
);
