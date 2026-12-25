use super::*;

fn window(width: f32) -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 900.0))
}

fn open(narrow: bool) -> Open {
    Open {
        narrow,
        title: TITLE,
        status: STATUS,
        left: Some(300.0),
        right: Some(320.0),
        bottom: Some(230.0),
        ..Default::default()
    }
}

#[test]
fn the_places_tile_the_window_with_lines_between_them() {
    let f = frame(window(1440.0), &open(false));
    let (left, right) = (f.left.unwrap(), f.right.unwrap());
    let (center, bottom) = (f.center.unwrap(), f.bottom.unwrap());
    assert_eq!(f.title.height(), TITLE);
    assert_eq!(f.status.height(), STATUS);
    assert_eq!(f.rail.width(), RAIL - LINE);
    assert_eq!(left.left(), RAIL);
    assert_eq!(left.width(), 300.0 - LINE);
    assert_eq!(right.width(), 320.0 - LINE);
    assert_eq!(bottom.height(), 230.0 - LINE);
    assert_eq!(center.bottom() + LINE, bottom.top());
    assert_eq!(center.left(), left.right() + LINE);
    assert_eq!(center.right() + LINE, right.left());
    assert_eq!(f.lines.len(), 4);
}

#[test]
fn the_sides_give_way_before_the_pages_do() {
    let f = frame(window(800.0), &open(false));
    assert!(f.center.unwrap().width() >= CENTER_LEAST - 0.5);
    let f = frame(window(200.0), &open(false));
    assert!(f.center.unwrap().width() >= 0.0);
    assert!(f.left.unwrap().width() >= 0.0);
}

#[test]
fn a_large_bottom_panel_takes_the_place_of_the_pages() {
    let f = frame(
        window(1440.0),
        &Open {
            bottom_large: true,
            ..open(false)
        },
    );
    assert!(f.center.is_none());
    assert_eq!(f.bottom.unwrap().top(), TITLE);
}

#[test]
fn a_narrow_window_has_one_place_under_the_row_of_icons() {
    let f = frame(window(400.0), &open(true));
    assert_eq!(f.rail.height(), RAIL_ROW);
    assert_eq!(f.left.unwrap().width(), 400.0);
    assert!(f.center.is_none() && f.right.is_none() && f.bottom.is_none());
    let shut = Open {
        narrow: true,
        status: STATUS,
        ..Default::default()
    };
    assert_eq!(frame(window(400.0), &shut).center.unwrap().width(), 400.0);
}
