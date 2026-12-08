use std::collections::HashMap;

use bevy::prelude::*;
use lay_out_the_board::{BoardPlugin, BoardSize, Tile, tile_position};

/// Runs the first frame of a game with a board of this size.
fn start(columns: u32, rows: u32) -> App {
    let mut app = App::new();
    app.insert_resource(BoardSize { columns, rows });
    app.add_plugins(BoardPlugin);
    app.update();
    app
}

/// Every tile that was spawned, with where its centre is.
fn tiles(app: &mut App) -> Vec<(Tile, Vec2)> {
    let mut query = app.world_mut().query::<(&Tile, &Transform)>();
    query
        .iter(app.world())
        .map(|(tile, transform)| (*tile, transform.translation.truncate()))
        .collect()
}

#[test]
fn the_middle_tile_of_three_by_three_is_at_the_origin() {
    let size = BoardSize {
        columns: 3,
        rows: 3,
    };
    let middle = Tile { column: 1, row: 1 };
    assert_eq!(tile_position(&size, middle), Vec2::ZERO);
}

#[test]
fn the_top_left_tile_is_up_and_to_the_left() {
    let size = BoardSize {
        columns: 3,
        rows: 3,
    };
    let corner = Tile { column: 0, row: 0 };
    assert_eq!(tile_position(&size, corner), Vec2::new(-72.0, 72.0));
}

#[test]
fn a_board_with_an_even_size_has_no_middle_tile() {
    let size = BoardSize {
        columns: 4,
        rows: 2,
    };
    let x = |column| tile_position(&size, Tile { column, row: 0 }).x;
    assert_eq!([x(0), x(1), x(2), x(3)], [-108.0, -36.0, 36.0, 108.0]);
    let y = |row| tile_position(&size, Tile { column: 0, row }).y;
    assert_eq!([y(0), y(1)], [36.0, -36.0]);
}

#[test]
fn the_game_spawns_one_entity_per_tile() {
    let mut app = start(4, 3);
    let spawned = tiles(&mut app);
    assert_eq!(spawned.len(), 12);
    let mut seen = HashMap::new();
    for (tile, _) in spawned {
        *seen.entry(tile).or_insert(0) += 1;
    }
    for column in 0..4 {
        for row in 0..3 {
            assert_eq!(seen.get(&Tile { column, row }), Some(&1));
        }
    }
}

#[test]
fn every_tile_stands_at_its_position() {
    let mut app = start(5, 2);
    let size = BoardSize {
        columns: 5,
        rows: 2,
    };
    for (tile, centre) in tiles(&mut app) {
        assert_eq!(centre, tile_position(&size, tile), "{tile:?}");
    }
}

#[test]
fn the_board_is_laid_out_only_once() {
    let mut app = start(2, 2);
    app.update();
    app.update();
    assert_eq!(tiles(&mut app).len(), 4);
}
