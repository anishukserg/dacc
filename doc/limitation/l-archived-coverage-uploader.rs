use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-archived-coverage-uploader",
    title: NonEmptyStr::new("Покрытие публикует архивный загрузчик со секретом"),
    violated: NonEmptyStr::new(
        "CI не исполняет сторонний бинарник без сопровождения рядом с секретом: публикация покрытия обходится без загрузчика codecov, архивированного 2026-08-12, и без токена внешнего сервиса (решение 18)."
    );
    status: LimitationStatus::Resolved(crate::work::w_coverage_badge)
);
