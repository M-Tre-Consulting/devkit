// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Touch gestures on horizontal rows and sliders inside a vertical page. Guards the change to Slint in
//! `vendor/i-slint-core`, see `vendor/README.md`.

use i_slint_backend_testing as testing;
use i_slint_core::input::{TouchHistory, TouchPhase};
use i_slint_core::lengths::LogicalPoint;
use i_slint_core::platform::{InternalEvent, WindowEvent};
use slint::ComponentHandle;
use std::time::Duration;

slint::slint! {
    #[edition = "1.19"]
    export component Page inherits Window {
        width: 400px;
        height: 800px;
        out property <length> page_y: page.content-y;
        out property <length> row_x: row.content-x;
        out property <int> clicks;
        out property <length> slider_x;
        page := Flickable {
            content-width: self.width;
            content-height: 4000px;
            // The row covers y from 200 to 260.
            row := Flickable {
                y: 200px;
                width: 100%;
                height: 60px;
                content-width: 2000px;
                content-height: self.height;
                TouchArea { width: 2000px; clicked => { root.clicks += 1; } }
            }
            // A slider from 270 to 300.
            TouchArea {
                y: 270px;
                height: 30px;
                clicked => { root.clicks += 1; }
                SwipeGestureHandler {
                    handle-swipe-left: true;
                    handle-swipe-right: true;
                    moved => { if self.swiping { root.slider_x = self.current-position.x; } }
                }
            }
            TouchArea { y: 300px; height: 3700px; clicked => { root.clicks += 1; } }
        }
    }
}

/// Starts the test platform. Once per test, because each one runs on its own thread.
fn page() -> Page {
    thread_local!(static PLATFORM: () = testing::init_no_event_loop());
    PLATFORM.with(|_| ());
    let page = Page::new().unwrap();
    page.show().unwrap();
    page
}

fn touch(page: &Page, phase: TouchPhase, x: f32, y: f32) {
    let event = InternalEvent::Touch {
        id: 0,
        position: LogicalPoint::new(x, y),
        phase,
        event_time: None,
        history: TouchHistory::default(),
    };
    page.window().dispatch_event_with_result(WindowEvent::internal(event)).unwrap();
}

/// Moves a finger in `steps` steps of 8 ms and leaves it on the screen.
fn drag(page: &Page, from: (f32, f32), by: (f32, f32), steps: u32) {
    touch(page, TouchPhase::Started, from.0, from.1);
    for i in 1..=steps {
        testing::mock_elapsed_time(Duration::from_millis(8));
        let part = i as f32 / steps as f32;
        touch(page, TouchPhase::Moved, from.0 + by.0 * part, from.1 + by.1 * part);
    }
}

fn swipe(page: &Page, from: (f32, f32), by: (f32, f32), steps: u32) {
    drag(page, from, by, steps);
    touch(page, TouchPhase::Ended, from.0 + by.0, from.1 + by.1);
}

fn wait(millis: u64) {
    for _ in 0..millis / 16 {
        testing::mock_elapsed_time(Duration::from_millis(16));
    }
}

#[test]
fn quick_sideways_swipe_moves_the_row() {
    let page = page();
    swipe(&page, (300., 230.), (-120., 0.), 5);
    assert!(page.get_row_x() < -80., "{}", page.get_row_x());
    let released_at = page.get_row_x();
    wait(3000);
    assert!(page.get_row_x() < released_at - 50., "no inertia: {}", page.get_row_x());
    assert_eq!((page.get_page_y(), page.get_clicks()), (0., 0));
}

#[test]
fn slanted_sideways_swipe_stays_on_the_row() {
    for steps in [5, 40] {
        let page = page();
        drag(&page, (300., 230.), (-120., -70.), steps);
        assert!(page.get_row_x() < -80., "{steps} steps: {}", page.get_row_x());
        // Even if the finger then moves up a lot.
        touch(&page, TouchPhase::Moved, 180., 20.);
        touch(&page, TouchPhase::Ended, 180., 20.);
        wait(100);
        assert_eq!((page.get_page_y(), page.get_clicks()), (0., 0));
    }
}

#[test]
fn vertical_swipe_that_starts_on_the_row_moves_the_page() {
    for steps in [5, 40] {
        let page = page();
        swipe(&page, (200., 230.), (-60., -150.), steps);
        wait(100);
        assert!(page.get_page_y() < -100., "{steps} steps: {}", page.get_page_y());
        assert_eq!((page.get_row_x(), page.get_clicks()), (0., 0));
    }
}

#[test]
fn slanted_swipe_outside_the_row_moves_the_page() {
    let page = page();
    swipe(&page, (300., 500.), (-150., -100.), 6);
    assert!(page.get_page_y() < -50., "{}", page.get_page_y());
    assert_eq!(page.get_row_x(), 0.);
}

#[test]
fn taps_reach_the_items() {
    let page = page();
    for (i, y) in [230., 285., 500.].into_iter().enumerate() {
        // Quick tap, then a slow one.
        for (j, hold) in [30, 200].into_iter().enumerate() {
            touch(&page, TouchPhase::Started, 100., y);
            testing::mock_elapsed_time(Duration::from_millis(hold));
            touch(&page, TouchPhase::Ended, 100., y);
            assert_eq!(page.get_clicks(), (i * 2 + j + 1) as i32, "y {y}, {hold} ms");
            wait(600);
        }
    }
}

#[test]
fn touch_stops_a_fling_without_a_click() {
    let page = page();
    swipe(&page, (200., 700.), (0., -300.), 6);
    wait(150);
    touch(&page, TouchPhase::Started, 200., 600.);
    let stopped_at = page.get_page_y();
    testing::mock_elapsed_time(Duration::from_millis(40));
    touch(&page, TouchPhase::Ended, 200., 600.);
    wait(500);
    assert_eq!((page.get_page_y(), page.get_clicks()), (stopped_at, 0));
    // The page is at rest, so the next tap counts.
    touch(&page, TouchPhase::Started, 200., 600.);
    testing::mock_elapsed_time(Duration::from_millis(40));
    touch(&page, TouchPhase::Ended, 200., 600.);
    assert_eq!(page.get_clicks(), 1);
}

#[test]
fn slider_follows_a_slanted_drag() {
    // Unlike a row, it has to notice the gesture before the finger leaves it.
    for steps in [10, 40] {
        let page = page();
        drag(&page, (100., 285.), (150., 80.), steps);
        assert_eq!(page.get_slider_x(), 250., "{steps} steps");
        touch(&page, TouchPhase::Moved, 260., 600.);
        touch(&page, TouchPhase::Ended, 260., 600.);
        wait(100);
        assert_eq!((page.get_slider_x(), page.get_page_y(), page.get_clicks()), (260., 0., 0));
    }
}

#[test]
fn vertical_swipe_that_starts_on_the_slider_moves_the_page() {
    let page = page();
    swipe(&page, (100., 285.), (30., -150.), 10);
    assert!(page.get_page_y() < -100., "{}", page.get_page_y());
    assert_eq!((page.get_slider_x(), page.get_clicks()), (0., 0));
}
