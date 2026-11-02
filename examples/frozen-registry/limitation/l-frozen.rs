use dacc_core::NonEmptyStr;

dacc_work::limitation!("l-frozen",
    title: NonEmptyStr::new("Ограничение образца"),
    violated: NonEmptyStr::new("Заявленное расходится с фактическим, и расхождение объявлено записью."),
);
