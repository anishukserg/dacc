#![expect(clippy::print_stdout, reason = "LINT-DEBT: 2 места на 2026-12-15")]
#![expect(clippy::unwrap_used, reason = "LINT-DEBT: 1 место на 2026-12-15")]
#![expect(missing_docs, reason = "LINT-DEBT: 1 место на 2026-12-15")]
fn main() {
    let anchors =
        dacc_scan::scan_anchors(&[std::path::Path::new("examples/demo-product/src")]).unwrap();
    for a in &anchors {
        println!(
            "{:<20} {}:{}-{} mode={}",
            a.id,
            a.file,
            a.line_start,
            a.line_end,
            a.mode.as_str()
        );
    }
    println!("total: {}", anchors.len());
}
