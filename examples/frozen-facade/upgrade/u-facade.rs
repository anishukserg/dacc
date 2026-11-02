use dacc::NonEmptyStr;

dacc::upgrade!("u-facade",
    from: NonEmptyStr::new("1.0.0"),
    to: NonEmptyStr::new("1.1.0"),
    subject: NonEmptyStr::new("Образец реестра на одном фасаде добавлен в рабочее пространство."),
    how: NonEmptyStr::new("Ничего делать не нужно: записи проекта не меняются.");
);
