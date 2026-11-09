use dacc_core::NonEmptyStr;
use dacc_work::LimitationStatus;

dacc_work::limitation!("l-single-form",
    title: NonEmptyStr::new("Один дом для формы правила, дубли запрещены"),
    violated: NonEmptyStr::new(
        "anchor_rules — «одно место на всех исполнителей», но механизма, который ловит копии формы правила, нет: дубль парсера не ловится."
    );
    status: LimitationStatus::Resolved(crate::work::w_single_form)
);
