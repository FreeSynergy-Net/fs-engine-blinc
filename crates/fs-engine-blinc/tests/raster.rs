//! Tests: the Blinc raster draws an element to a PNG of the asked size; without a graphics adapter it says so and draws nothing.

use blinc_layout::div::div;
use fs_core_engine_contract::{DrawTarget, FrameFormat};
use fs_engine_blinc::{BlincRaster, Raster, RasterFault};

#[test]
fn a_png_of_the_asked_size_or_the_named_absence_of_an_adapter() {
    BlincRaster::prepare();
    let drawn = BlincRaster.render(
        DrawTarget(1),
        div().w(40.0).h(20.0),
        64,
        32,
        FrameFormat::Png,
    );
    if BlincRaster::available() {
        let frame = drawn.expect("a frame");
        assert_eq!((frame.width, frame.height), (64, 32));
        assert_eq!(&frame.bytes[1..4], b"PNG", "a PNG signature");
    } else {
        assert_eq!(drawn.unwrap_err(), RasterFault::Unavailable);
    }
}

#[test]
fn a_format_the_raster_cannot_answer_and_an_empty_size_are_refused_first() {
    assert_eq!(
        BlincRaster
            .render(DrawTarget(1), div(), 8, 8, FrameFormat::JpegXl)
            .unwrap_err(),
        RasterFault::Format
    );
    assert_eq!(
        BlincRaster
            .render(DrawTarget(1), div(), 0, 8, FrameFormat::Png)
            .unwrap_err(),
        RasterFault::Size
    );
}
