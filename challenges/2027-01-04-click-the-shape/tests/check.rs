use std::f32::consts::PI;

use click_the_shape::{Circle, Point, Rect, Shape, clicked, total_area};

fn point(x: f32, y: f32) -> Point {
    Point { x, y }
}

/// Whether two areas are the same, give or take the rounding of an f32.
fn about(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.001
}

fn coin() -> Circle {
    Circle {
        centre: point(10.0, 10.0),
        radius: 5.0,
    }
}

fn card() -> Rect {
    Rect {
        corner: point(0.0, 0.0),
        width: 20.0,
        height: 8.0,
    }
}

#[test]
fn a_circle_knows_its_area() {
    assert!(about(coin().area(), 25.0 * PI));
}

#[test]
fn a_rect_knows_its_area() {
    assert!(about(card().area(), 160.0));
}

#[test]
fn a_circle_contains_its_centre_and_its_edge() {
    let coin = coin();
    assert!(coin.contains(point(10.0, 10.0)));
    assert!(coin.contains(point(15.0, 10.0)));
    assert!(coin.contains(point(10.0, 5.0)));
}

#[test]
fn a_circle_has_no_corners() {
    let coin = coin();
    assert!(!coin.contains(point(14.0, 14.0)));
    assert!(!coin.contains(point(16.0, 10.0)));
}

#[test]
fn a_rect_contains_its_inside_and_its_edge() {
    let card = card();
    assert!(card.contains(point(10.0, 4.0)));
    assert!(card.contains(point(0.0, 0.0)));
    assert!(card.contains(point(20.0, 8.0)));
}

#[test]
fn a_rect_ends_at_its_edges() {
    let card = card();
    assert!(!card.contains(point(21.0, 4.0)));
    assert!(!card.contains(point(10.0, 9.0)));
    assert!(!card.contains(point(-1.0, 4.0)));
    assert!(!card.contains(point(10.0, -1.0)));
}

#[test]
fn a_click_on_nothing_finds_nothing() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(card()), Box::new(coin())];
    assert_eq!(clicked(&shapes, point(50.0, 50.0)), None);
    assert_eq!(clicked(&[], point(0.0, 0.0)), None);
}

#[test]
fn a_click_finds_the_shape_under_it() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(card()), Box::new(coin())];
    assert_eq!(clicked(&shapes, point(1.0, 1.0)), Some(0));
    assert_eq!(clicked(&shapes, point(10.0, 14.0)), Some(1));
}

#[test]
fn the_shape_on_top_wins() {
    let coin_on_card: Vec<Box<dyn Shape>> = vec![Box::new(card()), Box::new(coin())];
    assert_eq!(clicked(&coin_on_card, point(10.0, 7.0)), Some(1));
    let card_on_coin: Vec<Box<dyn Shape>> = vec![Box::new(coin()), Box::new(card())];
    assert_eq!(clicked(&card_on_coin, point(10.0, 7.0)), Some(1));
}

#[test]
fn the_total_area_adds_every_shape() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(card()), Box::new(coin()), Box::new(card())];
    assert!(about(total_area(&shapes), 320.0 + 25.0 * PI));
    assert_eq!(total_area(&[]), 0.0);
}
