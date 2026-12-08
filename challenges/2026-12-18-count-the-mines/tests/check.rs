use bevy::prelude::*;
use count_the_mines::{Hint, Mine, MinesPlugin, Tile, is_neighbour};

/// Spawns a field from text, one character per tile: `*` is a mine and `.` a
/// safe tile. Then runs the first frame.
fn field(text: &str) -> App {
    let mut app = App::new();
    app.add_plugins(MinesPlugin);
    let lines = text.lines().map(str::trim).filter(|line| !line.is_empty());
    for (row, line) in lines.enumerate() {
        for (column, character) in line.chars().enumerate() {
            let tile = Tile {
                column: column as u32,
                row: row as u32,
            };
            if character == '*' {
                app.world_mut().spawn((tile, Mine));
            } else {
                app.world_mut().spawn(tile);
            }
        }
    }
    app.update();
    app
}

/// The field as text, one string per row. A mine is `*`, a safe tile shows its
/// hint, and a safe tile without a hint is `?`. A mine with a hint is `!`.
fn hints(app: &mut App) -> Vec<String> {
    let mut query = app.world_mut().query::<(&Tile, Option<&Hint>, Has<Mine>)>();
    let mut tiles: Vec<(Tile, char)> = query
        .iter(app.world())
        .map(|(tile, hint, mine)| {
            let shown = match (mine, hint) {
                (true, None) => '*',
                (true, Some(_)) => '!',
                (false, Some(hint)) => char::from_digit(u32::from(hint.0), 10).unwrap_or('#'),
                (false, None) => '?',
            };
            (*tile, shown)
        })
        .collect();
    tiles.sort_by_key(|(tile, _)| (tile.row, tile.column));
    let rows = tiles
        .iter()
        .map(|(tile, _)| tile.row + 1)
        .max()
        .unwrap_or(0);
    (0..rows)
        .map(|row| {
            tiles
                .iter()
                .filter(|(tile, _)| tile.row == row)
                .map(|(_, shown)| *shown)
                .collect()
        })
        .collect()
}

#[test]
fn tiles_that_touch_at_a_side_are_neighbours() {
    let middle = Tile { column: 1, row: 1 };
    assert!(is_neighbour(middle, Tile { column: 1, row: 0 }));
    assert!(is_neighbour(middle, Tile { column: 2, row: 1 }));
    assert!(is_neighbour(middle, Tile { column: 1, row: 2 }));
    assert!(is_neighbour(middle, Tile { column: 0, row: 1 }));
}

#[test]
fn tiles_that_touch_at_a_corner_are_neighbours() {
    let middle = Tile { column: 1, row: 1 };
    assert!(is_neighbour(middle, Tile { column: 0, row: 0 }));
    assert!(is_neighbour(middle, Tile { column: 2, row: 0 }));
    assert!(is_neighbour(middle, Tile { column: 0, row: 2 }));
    assert!(is_neighbour(middle, Tile { column: 2, row: 2 }));
}

#[test]
fn a_tile_is_not_its_own_neighbour() {
    let middle = Tile { column: 1, row: 1 };
    assert!(!is_neighbour(middle, middle));
}

#[test]
fn tiles_further_apart_are_not_neighbours() {
    let middle = Tile { column: 1, row: 1 };
    assert!(!is_neighbour(middle, Tile { column: 3, row: 1 }));
    assert!(!is_neighbour(middle, Tile { column: 1, row: 3 }));
    assert!(!is_neighbour(middle, Tile { column: 3, row: 3 }));
    assert!(!is_neighbour(middle, Tile { column: 2, row: 7 }));
}

#[test]
fn the_top_left_tile_has_neighbours_too() {
    let corner = Tile { column: 0, row: 0 };
    assert!(is_neighbour(corner, Tile { column: 1, row: 1 }));
    assert!(is_neighbour(Tile { column: 1, row: 0 }, corner));
    assert!(!is_neighbour(corner, Tile { column: 2, row: 0 }));
    assert!(!is_neighbour(Tile { column: 0, row: 2 }, corner));
}

#[test]
fn each_safe_tile_counts_the_mines_around_it() {
    let mut app = field(
        "
        *..
        ...
        ..*
        ",
    );
    assert_eq!(hints(&mut app), ["*10", "121", "01*"]);
}

#[test]
fn a_tile_far_from_the_mines_shows_0() {
    let mut app = field(
        "
        *....
        .....
        .....
        ",
    );
    assert_eq!(hints(&mut app), ["*1000", "11000", "00000"]);
}

#[test]
fn a_tile_surrounded_by_mines_shows_8() {
    let mut app = field(
        "
        ***
        *.*
        ***
        ",
    );
    assert_eq!(hints(&mut app), ["***", "*8*", "***"]);
}

#[test]
fn the_hints_are_counted_once_when_the_game_starts() {
    let mut app = field(
        "
        *.
        ..
        ",
    );
    app.world_mut().spawn((Tile { column: 2, row: 0 }, Mine));
    app.update();
    app.update();
    assert_eq!(hints(&mut app), ["*1*", "11"]);
}
