use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-directives-unchecked",
    title: NonEmptyStr::new("Свежесть файлов-директив не проверяется калиткой"),
    violated: NonEmptyStr::new(
        "Файлы-директивы агентов совпадают с порождёнными: калитка отказывает на устаревшем AGENTS.md."
    );
    status: LimitationStatus::Resolved(crate::work::w_directives_in_gate)
);
