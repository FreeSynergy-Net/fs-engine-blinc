//! Tests: the Blinc engine passes the conformance rows every engine passes, with the real Blinc raster when a graphics adapter exists.

use fs_core_engine_kit::{Outcome, run_engine};
use fs_engine_blinc::{BlincEngine, BlincRaster};

#[test]
fn the_blinc_engine_passes_the_rows_with_the_real_raster() {
    if !BlincRaster::available() {
        println!("no graphics adapter: the pixel rows are NOT RUN here");
        return;
    }
    let report = run_engine(&BlincEngine::new(BlincRaster));
    for row in &report.rows {
        println!("{} {:?}", row.name, row.outcome);
    }
    assert!(report.is_complete(), "{report:?}");
    assert!(report.rows.iter().all(|r| r.outcome == Outcome::Passed));
}
