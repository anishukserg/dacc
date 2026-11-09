use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-stale-docs",
    title: NonEmptyStr::new("Документы расходятся с инструментом"),
    violated: NonEmptyStr::new(
        "DACC.md, CONTRIBUTING.md и GUARANTEES.md описывают инструмент таким, какой он есть: реализованные команды не названы будущими, обещания имеют исполнителя, а реестровый крейт наследует линты рабочего пространства."
    );
    status: LimitationStatus::Resolved(crate::work::w_docs_truth)
);
