use dacc_core::NonEmptyStr;

dacc_work::upgrade!("u-frozen",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("Образец записей в форме 1.1 добавлен в рабочее пространство."),
    how: NonEmptyStr::new("Ничего делать не нужно: записи проекта не меняются."),
);
