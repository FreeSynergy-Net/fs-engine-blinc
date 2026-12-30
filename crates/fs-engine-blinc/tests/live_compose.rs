//! Headless smoke: the element of the live window (the presented windows in a row) is built and painted offscreen with the same
//! default look the live window loads. It needs a graphics adapter and says so when there is none. The real window, real input and the
//! clock tick cannot run here (they need a display).

use blinc_layout::div::div;
use fs_core_engine::{Cursor, DrawTarget};
use fs_engine_blinc::BlincRaster;
use fs_engine_blinc::live::{GAP, Presented, compose};

#[test]
fn two_windows_in_a_row_paint_at_their_places() {
    if !BlincRaster::available() {
        eprintln!("no graphics adapter: the headless smoke is skipped");
        return;
    }
    BlincRaster::prepare();
    let presented = vec![
        Presented {
            target: DrawTarget(1),
            width: 60,
            height: 40,
            root: div().w(60.0).h(40.0).class("smoke-red"),
            cursor: Cursor::Default,
        },
        Presented {
            target: DrawTarget(2),
            width: 50,
            height: 30,
            root: div().w(50.0).h(30.0).class("smoke-blue"),
            cursor: Cursor::Default,
        },
    ];
    let once = std::rc::Rc::new(std::cell::RefCell::new(Some(compose(presented))));
    let (width, height) = (60 + GAP + 50, 40);
    let mut ui = blinc_recorder::testing::Headless::new(width, height).expect("a headless window");
    ui.css(fs_engine_blinc::DEFAULT_LOOK);
    ui.css(".smoke-red { background: #ff0000; } .smoke-blue { background: #0000ff; }");
    let take = once.clone();
    ui.mount(move |_| take.borrow_mut().take().unwrap_or_else(div));
    let shot = ui.snapshot().expect("a picture");
    let pixel = |x: u32, y: u32| {
        let at = ((y * shot.width + x) * 4) as usize;
        [shot.data[at], shot.data[at + 1], shot.data[at + 2]]
    };
    assert!(
        pixel(10, 10)[0] > 200 && pixel(10, 10)[2] < 60,
        "the first window is red"
    );
    let second = 60 + GAP + 10;
    assert!(
        pixel(second, 10)[2] > 200 && pixel(second, 10)[0] < 60,
        "the second window is blue"
    );
}
