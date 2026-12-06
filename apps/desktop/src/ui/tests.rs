use gpui::{Bounds, point, px, size};

use super::slider_fraction;

#[test]
fn a_slider_press_maps_to_its_place_along_the_track_and_stays_inside() {
    let track = Bounds::new(point(px(100.), px(0.)), size(px(200.), px(20.)));
    assert_eq!(slider_fraction(track, point(px(200.), px(5.))), 0.5);
    assert_eq!(slider_fraction(track, point(px(50.), px(5.))), 0.0);
    assert_eq!(slider_fraction(track, point(px(900.), px(5.))), 1.0);
    // A track that has not been drawn yet has no width.
    assert_eq!(
        slider_fraction(Bounds::default(), point(px(5.), px(5.))),
        0.0
    );
}
