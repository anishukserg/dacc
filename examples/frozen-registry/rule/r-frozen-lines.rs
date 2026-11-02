dacc_work::rule!("r-frozen-lines",
    origin: crate::adr::adr_2026_001,
    measure: dacc_rules::Measure::FileLines { limit: 500, test_limit: 500 },
    known: &[],
);
