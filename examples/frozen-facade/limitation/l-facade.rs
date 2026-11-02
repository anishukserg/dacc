use dacc::NonEmptyStr;

dacc::limitation!("l-facade",
    title: NonEmptyStr::new("Ограничение образца фасада"),
    violated: NonEmptyStr::new("Заявленное расходится с фактическим, и расхождение объявлено записью.");
);
