use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-landing-right-unenforced",
    title: NonEmptyStr::new("Право приземления объявлено, но не исполняется"),
    violated: NonEmptyStr::new(
        "Rights несёт три независимых права, но landing не читает ни одна команда: work land не сверяет приземление с правом профиля, а допуск выдачи читает только authorship и irreversible."
    );
    status: LimitationStatus::Resolved(crate::work::w_landing_right_enforced)
);