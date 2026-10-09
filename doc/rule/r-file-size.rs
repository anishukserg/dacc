dacc_work::rule!("r-file-size",
    origin: crate::adr::adr_2026_040,
    measure: dacc_rules::Measure::FileLines { limit: 500, test_limit: 500 },
    known: &[
        dacc_work::Known {
            path: "crates/dacc-cli/src/gate.rs",
            measure: 987,
            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_cli_modules),
        },
        dacc_work::Known {
            path: "crates/dacc-cli/src/hooks.rs",
            measure: 515,
            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_cli_modules),
        },
        dacc_work::Known {
            path: "crates/dacc-cli/src/message.rs",
            measure: 666,
            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_cli_modules),
        },
        dacc_work::Known {
            path: "crates/dacc-cli/src/work.rs",
            measure: 1078,
            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_cli_modules),
        },
        dacc_work::Known {
            path: "crates/dacc-cli/tests/work_commands.rs",
            measure: 626,
            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_cli_modules),
        },
        dacc_work::Known {
            path: "crates/dacc-scan/src/lib.rs",
            measure: 650,
            discharge: dacc_work::DebtDischarge::ByWork(crate::work::w_split_scan_lib),
        },
    ],
);
