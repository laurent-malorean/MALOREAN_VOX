//! Mise en page du panneau d'écoute : taille, place sur les écrans, barres du niveau du micro, place des éléments.
//! Chiffres attendus : doc/changes/dictee/ui-plan.md, « Taille et place ».

use domain::dictation::MicLevel;
use macos::panel_layout::{
    Placement, Rect, ScreenFrame, ScreenId, Shape, Size, bar_frames, bar_heights, from_top_left,
    indicator_frame, panel_frame, panel_size, text_layout,
};

const MAIN: ScreenId = ScreenId(1);
const SECOND: ScreenId = ScreenId(2);

const fn rect(x: f64, y: f64, width: f64, height: f64) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

const fn size(width: f64, height: f64) -> Size {
    Size { width, height }
}

/// Écran principal de 1 920 × 1 080 points à l'origine (barre des menus de 25 pt), second de 2 560 × 1 440 points à
/// sa droite (Dock de 70 pt en bas).
fn two_screens() -> Vec<ScreenFrame> {
    vec![
        ScreenFrame {
            id: MAIN,
            frame: rect(0.0, 0.0, 1920.0, 1080.0),
            visible: rect(0.0, 0.0, 1920.0, 1055.0),
        },
        ScreenFrame {
            id: SECOND,
            frame: rect(1920.0, 0.0, 2560.0, 1440.0),
            visible: rect(1920.0, 70.0, 2560.0, 1370.0),
        },
    ]
}

fn placed(
    screens: &[ScreenFrame],
    kept: Option<ScreenId>,
    front: Option<Rect>,
    panel: Size,
) -> Placement {
    panel_frame(screens, kept, front, panel).expect("un écran est branché")
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "attendu {expected}, obtenu {actual}"
    );
}

// --- Taille ---

#[test]
fn starting_and_listening_are_168_by_40_points() {
    assert_eq!(panel_size(Shape::Bars), size(168.0, 40.0));
}

#[test]
fn a_text_takes_its_width_rounded_up_plus_56_points() {
    assert_eq!(
        panel_size(Shape::Text { text_width: 300.2 }),
        size(357.0, 40.0)
    );
}

#[test]
fn a_short_text_keeps_the_width_of_the_listening_panel() {
    assert_eq!(
        panel_size(Shape::Text { text_width: 60.0 }),
        size(168.0, 40.0)
    );
}

#[test]
fn a_text_of_464_points_still_fits_on_one_line_of_520_points() {
    assert_eq!(
        panel_size(Shape::Text { text_width: 464.0 }),
        size(520.0, 40.0)
    );
}

#[test]
fn a_longer_text_goes_on_two_lines_of_520_points() {
    assert_eq!(
        panel_size(Shape::Text { text_width: 464.5 }),
        size(520.0, 58.0)
    );
    assert_eq!(
        panel_size(Shape::Text { text_width: 900.0 }),
        size(520.0, 58.0)
    );
}

// --- Place ---

// @spec dictee.montrer-l-ecoute.autre-ecran
#[test]
fn the_panel_goes_to_the_screen_of_the_front_window_centered_in_its_lower_half() {
    let front = rect(2300.0, 400.0, 1200.0, 800.0);

    let placement = placed(&two_screens(), None, Some(front), size(168.0, 40.0));

    assert_eq!(placement.screen, SECOND);
    let center = placement.frame.x + placement.frame.width / 2.0;
    assert!(
        (center - (1920.0 + 2560.0 / 2.0)).abs() <= 1.0,
        "centre horizontal : {center}"
    );
    assert!(
        placement.frame.y >= 0.0 && placement.frame.y + placement.frame.height <= 1440.0 / 2.0,
        "moitié basse : {:?}",
        placement.frame
    );
}

#[test]
fn the_bottom_of_the_panel_is_56_points_above_the_bottom_of_the_visible_area() {
    let placement = placed(&two_screens(), None, None, size(168.0, 40.0));

    assert_eq!(placement.screen, MAIN);
    assert_eq!(placement.frame, rect(876.0, 56.0, 168.0, 40.0));

    let on_second = placed(&two_screens(), Some(SECOND), None, size(446.0, 40.0));
    assert_eq!(on_second.frame, rect(2977.0, 126.0, 446.0, 40.0));
}

// @spec dictee.montrer-l-ecoute.position
#[test]
fn the_panel_is_centered_on_the_screen_not_on_the_visible_area_when_the_dock_is_on_a_side() {
    // Écran de 1 512 × 982 pt, Dock de 60 pt sur son côté droit : la zone visible est décalée de 30 pt du centre.
    let screen = ScreenFrame {
        id: MAIN,
        frame: rect(0.0, 0.0, 1512.0, 982.0),
        visible: rect(0.0, 0.0, 1452.0, 957.0),
    };

    let placement = placed(&[screen], None, None, size(168.0, 40.0));

    assert_eq!(placement.frame, rect(672.0, 56.0, 168.0, 40.0));
}

#[test]
fn a_panel_wider_than_the_room_left_by_the_dock_is_pushed_inside_the_visible_area() {
    let screen = ScreenFrame {
        id: MAIN,
        frame: rect(0.0, 0.0, 600.0, 400.0),
        visible: rect(0.0, 0.0, 530.0, 400.0),
    };

    let placement = placed(&[screen], None, None, size(520.0, 40.0));

    assert_eq!(placement.frame, rect(10.0, 56.0, 520.0, 40.0));
}

#[test]
fn without_a_front_window_the_main_screen_is_taken() {
    let placement = placed(&two_screens(), None, None, size(168.0, 40.0));

    assert_eq!(placement.screen, MAIN);
}

#[test]
fn a_front_window_off_every_screen_leaves_the_main_screen() {
    let front = rect(-5000.0, -5000.0, 100.0, 100.0);

    let placement = placed(&two_screens(), None, Some(front), size(168.0, 40.0));

    assert_eq!(placement.screen, MAIN);
}

#[test]
fn a_window_across_two_screens_picks_the_one_holding_most_of_it() {
    let mostly_main = rect(1500.0, 100.0, 600.0, 400.0);
    let mostly_second = rect(1800.0, 100.0, 600.0, 400.0);

    let screens = two_screens();
    assert_eq!(
        placed(&screens, None, Some(mostly_main), size(168.0, 40.0)).screen,
        MAIN
    );
    assert_eq!(
        placed(&screens, None, Some(mostly_second), size(168.0, 40.0)).screen,
        SECOND
    );
}

#[test]
fn a_window_within_the_width_of_one_screen_is_not_on_its_neighbour() {
    let front = rect(1600.0, 400.0, 100.0, 900.0);

    assert_eq!(
        placed(&two_screens(), None, Some(front), size(168.0, 40.0)).screen,
        MAIN
    );
}

#[test]
fn the_shared_area_decides_not_the_sides() {
    // Sur l'écran principal : 220 × 880 pt ; sur le second : 180 × 1 000 pt.
    let front = rect(1700.0, 200.0, 400.0, 1000.0);

    assert_eq!(
        placed(&two_screens(), None, Some(front), size(168.0, 40.0)).screen,
        MAIN
    );
}

#[test]
fn a_tall_window_mostly_on_the_second_screen_goes_there() {
    // Sur l'écran principal : 20 × 1 080 pt ; sur le second : 380 × 1 440 pt.
    let front = rect(1900.0, -200.0, 400.0, 1800.0);

    assert_eq!(
        placed(&two_screens(), None, Some(front), size(168.0, 40.0)).screen,
        SECOND
    );
}

#[test]
fn a_window_above_the_top_of_the_main_screen_goes_to_the_taller_second_screen() {
    // Au-dessus des 1 080 pt de l'écran principal : seuls 180 × 240 pt sont sur le second écran.
    let front = rect(1500.0, 1200.0, 600.0, 900.0);

    assert_eq!(
        placed(&two_screens(), None, Some(front), size(168.0, 40.0)).screen,
        SECOND
    );
}

#[test]
fn with_stacked_screens_the_window_goes_to_the_one_holding_most_of_its_height() {
    let stacked = [
        ScreenFrame {
            id: MAIN,
            frame: rect(0.0, 0.0, 1920.0, 1080.0),
            visible: rect(0.0, 0.0, 1920.0, 1055.0),
        },
        ScreenFrame {
            id: SECOND,
            frame: rect(0.0, 1080.0, 1920.0, 1080.0),
            visible: rect(0.0, 1080.0, 1920.0, 1080.0),
        },
    ];
    let mostly_main = rect(100.0, 800.0, 600.0, 400.0);
    let mostly_second = rect(100.0, 950.0, 600.0, 400.0);

    assert_eq!(
        placed(&stacked, None, Some(mostly_main), size(168.0, 40.0)).screen,
        MAIN
    );
    assert_eq!(
        placed(&stacked, None, Some(mostly_second), size(168.0, 40.0)).screen,
        SECOND
    );
}

#[test]
fn the_kept_screen_stays_even_when_the_front_window_moves_to_another_screen() {
    let front_on_main = rect(100.0, 100.0, 800.0, 600.0);

    let placement = placed(
        &two_screens(),
        Some(SECOND),
        Some(front_on_main),
        size(357.0, 40.0),
    );

    assert_eq!(placement.screen, SECOND);
    assert_close(
        placement.frame.x + placement.frame.width / 2.0,
        1920.0 + 1280.0,
    );
}

#[test]
fn a_kept_screen_unplugged_gives_the_main_screen() {
    let front_on_second = rect(2300.0, 400.0, 1200.0, 800.0);
    let main_only = &two_screens()[..1];

    let placement = placed(
        main_only,
        Some(SECOND),
        Some(front_on_second),
        size(168.0, 40.0),
    );

    assert_eq!(placement.screen, MAIN);
    assert_eq!(placement.frame, rect(876.0, 56.0, 168.0, 40.0));
}

#[test]
fn the_panel_is_recentred_on_the_same_screen_when_its_width_changes() {
    let screens = two_screens();
    let first = placed(
        &screens,
        None,
        Some(rect(2300.0, 400.0, 1200.0, 800.0)),
        size(168.0, 40.0),
    );
    let front_now_on_main = rect(100.0, 100.0, 800.0, 600.0);

    let wider = placed(
        &screens,
        Some(first.screen),
        Some(front_now_on_main),
        size(446.0, 40.0),
    );

    assert_eq!(wider.screen, SECOND);
    assert_close(
        wider.frame.x + wider.frame.width / 2.0,
        first.frame.x + first.frame.width / 2.0,
    );
    assert_close(wider.frame.y, first.frame.y);
}

#[test]
fn without_any_screen_there_is_no_place() {
    assert_eq!(panel_frame(&[], None, None, size(168.0, 40.0)), None);
    assert_eq!(panel_frame(&[], Some(MAIN), None, size(168.0, 40.0)), None);
}

// --- Barres du niveau du micro ---

#[test]
fn at_level_zero_every_bar_is_4_points_high() {
    assert_eq!(bar_heights(MicLevel::ZERO), [4.0; 12]);
}

#[test]
fn bar_heights_follow_the_fixed_profile_rounded_to_half_a_point() {
    assert_eq!(
        bar_heights(MicLevel::new(0.4)),
        [
            8.5, 11.0, 13.5, 10.5, 14.0, 12.0, 9.5, 13.0, 11.5, 14.0, 10.0, 8.0
        ]
    );
}

#[test]
fn at_full_level_bars_are_capped_at_20_points() {
    assert_eq!(
        bar_heights(MicLevel::new(1.0)),
        [
            15.5, 20.0, 20.0, 20.0, 20.0, 20.0, 18.0, 20.0, 20.0, 20.0, 19.5, 14.0
        ]
    );
}

#[test]
fn the_indicator_is_a_10_point_dot_at_the_start_of_the_centred_content() {
    // marge, voyant 10, écart 12, barres 69 : 91 pt centrés dans 168 pt.
    assert_eq!(indicator_frame(), rect(38.5, 15.0, 10.0, 10.0));
}

#[test]
fn bars_are_3_points_wide_3_points_apart_after_the_indicator_and_centred_vertically() {
    let frames = bar_frames(MicLevel::new(0.4));

    assert_eq!(frames[0], rect(60.5, 15.75, 3.0, 8.5));
    assert_eq!(frames[1], rect(66.5, 14.5, 3.0, 11.0));
    assert_eq!(frames[11], rect(126.5, 16.0, 3.0, 8.0));
    assert_close(frames[11].x + frames[11].width - indicator_frame().x, 91.0);
}

#[test]
fn bars_do_not_move_sideways_with_the_level() {
    let quiet = bar_frames(MicLevel::ZERO);
    let loud = bar_frames(MicLevel::new(1.0));

    for (a, b) in quiet.iter().zip(loud.iter()) {
        assert_close(a.x, b.x);
    }
    assert_eq!(quiet[4], rect(84.5, 18.0, 3.0, 4.0));
}

// --- Pictogramme et texte ---

#[test]
fn on_one_line_the_glyph_and_text_have_16_point_margins() {
    let layout = text_layout(size(357.0, 40.0), 300.2);

    assert_eq!(layout.glyph, rect(16.0, 12.0, 16.0, 16.0));
    assert_eq!(layout.text, rect(40.0, 11.0, 301.0, 18.0));
}

#[test]
fn a_short_text_is_centred_in_the_minimum_width() {
    let layout = text_layout(size(168.0, 40.0), 60.0);

    // contenu : 16 + 8 + 60 = 84 pt, centré dans 168 pt.
    assert_eq!(layout.glyph, rect(42.0, 12.0, 16.0, 16.0));
    assert_eq!(layout.text, rect(66.0, 11.0, 60.0, 18.0));
}

#[test]
fn on_two_lines_the_text_is_464_points_wide_and_36_points_high() {
    let layout = text_layout(size(520.0, 58.0), 700.0);

    assert_eq!(layout.glyph, rect(16.0, 21.0, 16.0, 16.0));
    assert_eq!(layout.text, rect(40.0, 11.0, 464.0, 36.0));
}

// --- Propriétés ---

proptest::proptest! {
    /// Toute largeur de texte donne une capsule de 168 à 520 pt, d'une ou deux lignes, dont le texte tient dans le
    /// panneau.
    #[test]
    fn any_text_width_gives_a_bounded_panel(text_width in 0.0_f64..2000.0) {
        let panel = panel_size(Shape::Text { text_width });
        proptest::prop_assert!((168.0..=520.0).contains(&panel.width));
        proptest::prop_assert!(panel.height == 40.0 || panel.height == 58.0);
        let layout = text_layout(panel, text_width);
        proptest::prop_assert!(layout.glyph.x >= 16.0);
        proptest::prop_assert!(layout.text.x + layout.text.width <= panel.width - 16.0 + 1e-9);
    }

    /// Sur tout écran dont la zone visible fait plus de 520 pt de large et 228 pt de haut, le panneau est entièrement
    /// dans la zone visible (hypothèse du plan d'interface).
    #[test]
    fn the_panel_stays_inside_the_visible_area(
        x in -4000.0_f64..4000.0,
        y in -2000.0_f64..2000.0,
        width in 521.0_f64..6000.0,
        height in 229.0_f64..4000.0,
        text_width in 0.0_f64..2000.0,
    ) {
        let visible = rect(x, y, width, height);
        let screens = [ScreenFrame { id: MAIN, frame: visible, visible }];
        let panel = panel_size(Shape::Text { text_width });
        let frame = placed(&screens, None, None, panel).frame;
        proptest::prop_assert!(frame.x >= visible.x);
        proptest::prop_assert!(frame.x + frame.width <= visible.x + visible.width + 1e-9);
        proptest::prop_assert!(frame.y >= visible.y);
        proptest::prop_assert!(frame.y + frame.height <= visible.y + visible.height / 2.0 + 1e-9);
    }
}

// --- Fenêtre de l'application au premier plan ---

#[test]
fn a_window_frame_measured_from_the_top_of_the_main_screen_is_turned_to_appkit_coordinates() {
    // Écran principal de 1 080 pt de haut : une fenêtre à 100 pt du haut, de 300 pt de haut, a son bas à 680 pt.
    assert_eq!(
        from_top_left(rect(200.0, 100.0, 500.0, 300.0), 1080.0),
        rect(200.0, 680.0, 500.0, 300.0)
    );
    // Second écran plus haut que le principal : au-dessous de son bas, l'ordonnée devient négative.
    assert_eq!(
        from_top_left(rect(2000.0, 1200.0, 400.0, 200.0), 1080.0),
        rect(2000.0, -320.0, 400.0, 200.0)
    );
}
