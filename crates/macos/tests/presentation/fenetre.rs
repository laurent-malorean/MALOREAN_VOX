//! La fenêtre de l'application au premier plan, choisie dans la liste des fenêtres de macOS (de l'avant vers
//! l'arrière) : la première fenêtre ordinaire (couche 0) de son processus.

use macos::front_window::{WindowInfo, front_window_of};
use macos::panel_layout::Rect;

const FRONT_PID: i32 = 42;

const fn window(pid: i32, layer: i64, x: f64) -> WindowInfo {
    WindowInfo {
        pid,
        layer,
        bounds: Rect {
            x,
            y: 50.0,
            width: 800.0,
            height: 600.0,
        },
    }
}

#[test]
fn the_first_ordinary_window_of_the_front_process_is_taken() {
    let windows = [
        window(7, 0, 10.0),
        window(FRONT_PID, 3, 20.0),
        window(FRONT_PID, 0, 30.0),
        window(FRONT_PID, 0, 40.0),
    ];

    let frame = front_window_of(&windows, FRONT_PID).expect("une fenêtre ordinaire");

    assert_eq!(frame.x, 30.0);
}

#[test]
fn a_process_without_an_ordinary_window_has_no_frame() {
    let windows = [window(7, 0, 10.0), window(FRONT_PID, 25, 20.0)];

    assert_eq!(front_window_of(&windows, FRONT_PID), None);
    assert_eq!(front_window_of(&[], FRONT_PID), None);
}
