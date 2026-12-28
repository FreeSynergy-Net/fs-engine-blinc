//! Tests: the live raster keeps the element of each window in its own slot, answers a frame with empty bytes and refuses a call from a
//! thread that is not the thread of the loop. Each test runs on its own thread (the state is thread-local).

use blinc_layout::div::div;
use fs_core_engine_contract::{DrawTarget, FrameFormat};
use fs_engine_blinc::live::{GAP, desktop_size};
use fs_engine_blinc::{Raster, RasterFault, WindowRaster};

const A: DrawTarget = DrawTarget(1);
const B: DrawTarget = DrawTarget(2);

#[test]
fn render_takes_the_div_into_the_slot_and_answers_an_empty_frame() {
    WindowRaster::enter_loop();
    let frame = WindowRaster
        .render(A, div().w(40.0).h(20.0), 40, 20, FrameFormat::Png)
        .expect("a frame");
    assert!(
        frame.bytes.is_empty(),
        "a live raster presents, it returns no bytes"
    );
    assert_eq!((frame.width, frame.height), (40, 20));
    assert_eq!(WindowRaster::latest(), Some(A));
    let taken = WindowRaster::take_all();
    assert_eq!(taken.len(), 1);
    assert_eq!(
        (taken[0].target, taken[0].width, taken[0].height),
        (A, 40, 20)
    );
}

#[test]
fn a_call_off_the_thread_of_the_loop_is_refused_and_keeps_nothing() {
    // this test thread never entered the loop
    let drawn = WindowRaster.render(A, div(), 8, 8, FrameFormat::Png);
    assert_eq!(drawn.unwrap_err(), RasterFault::Unavailable);
    assert_eq!(WindowRaster::targets().len(), 0);
    // a thread that entered the loop does not make another thread present
    WindowRaster::enter_loop();
    let other = std::thread::spawn(|| WindowRaster.render(A, div(), 8, 8, FrameFormat::Png));
    assert_eq!(
        other.join().expect("thread").unwrap_err(),
        RasterFault::Unavailable
    );
    assert_eq!(WindowRaster::targets().len(), 0);
}

#[test]
fn two_targets_keep_separate_slots_in_the_order_of_their_first_draw() {
    WindowRaster::enter_loop();
    WindowRaster
        .render(A, div(), 40, 20, FrameFormat::Png)
        .expect("a");
    WindowRaster
        .render(B, div(), 30, 25, FrameFormat::Png)
        .expect("b");
    WindowRaster
        .render(A, div(), 41, 21, FrameFormat::Png)
        .expect("a again");
    assert_eq!(WindowRaster::targets(), vec![A, B]);
    assert_eq!(WindowRaster::latest(), Some(A));
    let taken = WindowRaster::take_all();
    let sizes: Vec<_> = taken
        .iter()
        .map(|p| (p.target, p.width, p.height))
        .collect();
    assert_eq!(sizes, vec![(A, 41, 21), (B, 30, 25)]);
    // a window not drawn since the last take stays in the list (its place stays), with an empty element
    assert_eq!(WindowRaster::take_all().len(), 2);
}

#[test]
fn a_forgotten_target_is_not_presented_any_more() {
    WindowRaster::enter_loop();
    WindowRaster
        .render(A, div(), 40, 20, FrameFormat::Png)
        .expect("a");
    WindowRaster
        .render(B, div(), 30, 25, FrameFormat::Png)
        .expect("b");
    WindowRaster.forget(A);
    assert_eq!(WindowRaster::targets(), vec![B]);
    assert_eq!(WindowRaster::latest(), Some(B));
    assert_eq!(WindowRaster::take_all().len(), 1);
}

#[test]
fn format_and_size_are_refused_like_the_offscreen_raster_does() {
    WindowRaster::enter_loop();
    assert_eq!(
        WindowRaster
            .render(A, div(), 8, 8, FrameFormat::JpegXl)
            .unwrap_err(),
        RasterFault::Format
    );
    assert_eq!(
        WindowRaster
            .render(A, div(), 0, 8, FrameFormat::Png)
            .unwrap_err(),
        RasterFault::Size
    );
}

#[test]
fn the_size_of_the_live_window_is_the_row_of_its_windows() {
    assert_eq!(desktop_size(&[]), (0, 0));
    assert_eq!(desktop_size(&[(800, 576)]), (800, 576));
    assert_eq!(
        desktop_size(&[(800, 576), (400, 300)]),
        (800 + GAP + 400, 576)
    );
}
