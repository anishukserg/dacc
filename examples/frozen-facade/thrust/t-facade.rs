use dacc::NonEmptyStr;

dacc::thrust!("t-facade",
    title: NonEmptyStr::new("Образец реестра на одном фасаде"),
    outcome: NonEmptyStr::new("Реестр с единственной зависимостью от dacc собирается каждым выпуском 1.x без правок.");
);
