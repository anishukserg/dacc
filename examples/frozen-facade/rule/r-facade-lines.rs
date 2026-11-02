use dacc::Measure;

dacc::rule!("r-facade-lines",
    origin: crate::adr::adr_2026_001,
    measure: Measure::FileLines { limit: 500, test_limit: 500 },
    known: &[],
);
