//! Tests: the Blinc engine passes the conformance rows every engine passes, with the real Blinc raster when a graphics adapter exists.

use fs_core_engine_kit::{Outcome, run_engine};
use fs_engine_blinc::{BlincEngine, BlincRaster};

#[test]
fn the_blinc_engine_passes_the_rows_with_the_real_raster() {
    if !BlincRaster::available() {
        // never green by silence: the line names it, and a runner that must have an adapter sets FS_REQUIRE_GRAPHICS
        eprintln!("NOT RUN: no graphics adapter, the pixel rows E1 to E7 did not run here");
        assert!(
            std::env::var_os("FS_REQUIRE_GRAPHICS").is_none()
                && std::env::var_os("TEST_REQUIRE_GRAPHICS").is_none(),
            "FS_REQUIRE_GRAPHICS or TEST_REQUIRE_GRAPHICS is set but there is no graphics adapter"
        );
        return;
    }
    let report = run_engine(&BlincEngine::new(BlincRaster));
    for row in &report.rows {
        println!("{} {:?}", row.name, row.outcome);
    }
    assert!(report.is_complete(), "{report:?}");
    assert!(report.rows.iter().all(|r| r.outcome == Outcome::Passed));
}
