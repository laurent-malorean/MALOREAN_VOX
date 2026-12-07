//! La fenêtre de l'application au premier plan, choisie dans la liste des fenêtres de macOS (de l'avant vers
//! l'arrière) : la première fenêtre ordinaire (couche 0) de son processus.

use macos::front_window::{WindowInfo, front_window_of, window_info};
use macos::panel_layout::Rect;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSDictionary, NSNumber, NSString};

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

#[test]
fn a_window_description_of_macos_is_read_field_by_field() {
    let description = description(
        &[("kCGWindowOwnerPID", 42.0), ("kCGWindowLayer", 0.0)],
        Some([10.0, 20.0, 800.0, 600.0]),
    );

    assert_eq!(
        window_info(&description),
        Some(WindowInfo {
            pid: 42,
            layer: 0,
            bounds: Rect {
                x: 10.0,
                y: 20.0,
                width: 800.0,
                height: 600.0
            },
        })
    );
}

#[test]
fn a_window_description_missing_a_field_is_skipped() {
    let no_bounds = description(
        &[("kCGWindowOwnerPID", 42.0), ("kCGWindowLayer", 0.0)],
        None,
    );
    let no_layer = description(&[("kCGWindowOwnerPID", 42.0)], Some([0.0, 0.0, 1.0, 1.0]));
    let no_pid = description(&[("kCGWindowLayer", 0.0)], Some([0.0, 0.0, 1.0, 1.0]));

    assert_eq!(window_info(&no_bounds), None);
    assert_eq!(window_info(&no_layer), None);
    assert_eq!(window_info(&no_pid), None);
}

/// Une description de fenêtre comme celles de la liste de macOS : nombres, et cadre `[X, Y, Width, Height]`.
fn description(
    numbers: &[(&str, f64)],
    bounds: Option<[f64; 4]>,
) -> Retained<NSDictionary<NSString, AnyObject>> {
    let mut keys: Vec<Retained<NSString>> = Vec::new();
    let mut values: Vec<Retained<AnyObject>> = Vec::new();
    for (key, value) in numbers {
        keys.push(NSString::from_str(key));
        values.push(NSNumber::new_f64(*value).into());
    }
    if let Some(frame) = bounds {
        let names = ["X", "Y", "Width", "Height"].map(NSString::from_str);
        let numbers = frame.map(NSNumber::new_f64);
        let name_refs: Vec<&NSString> = names.iter().map(|n| &**n).collect();
        let number_refs: Vec<&NSNumber> = numbers.iter().map(|n| &**n).collect();
        let rect: Retained<NSDictionary<NSString, NSNumber>> =
            NSDictionary::from_slices(&name_refs, &number_refs);
        keys.push(NSString::from_str("kCGWindowBounds"));
        values.push(rect.into());
    }
    let key_refs: Vec<&NSString> = keys.iter().map(|k| &**k).collect();
    let value_refs: Vec<&AnyObject> = values.iter().map(|v| &**v).collect();
    NSDictionary::from_slices(&key_refs, &value_refs)
}
