dacc_work::rule!("r-file-size",
    origin: crate::adr::adr_2026_040,
    measure: dacc_rules::Measure::FileLines { limit: 500, test_limit: 500 },
    known: &[],
);
