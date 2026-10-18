use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-0-6-0-introduces-norm",
    from: NonEmptyStr::new("0.5.2"),
    to: NonEmptyStr::new("0.6.0"),
    subject: NonEmptyStr::new("decisions and specifications carry a norm marker"),
    how: NonEmptyStr::new(
        "add introduces_norm: false to every adr! and rfc! record; mark it true where a document declares a norm, and record an obligation or land a Decision/Specification work for it; the field is written after breaking: in an adr! and after decided_at: in an rfc! (the order of fields in the macro is free; do not insert it after a multi-line decided_by: &[ ... ] because the line lands inside the list); a mechanical edit that puts introduces_norm: false after the breaking: line of every adr! and after the decided_at: line of every rfc! is enough; a decision or specification marked true needs an executor or an obligation! record, otherwise the registry does not compile"
    ),
);