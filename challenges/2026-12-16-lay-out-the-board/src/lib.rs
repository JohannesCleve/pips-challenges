//! Lay out the board, Pip's challenge for 16 December 2026.
//! The rules and hints: https://johannescleve.com/challenges/2026-12-16-lay-out-the-board/

use bevy::prelude::*;

/// How wide and tall a tile is.
pub const TILE_SIZE: f32 = 64.0;

/// The space between two tiles.
pub const GAP: f32 = 8.0;

/// How many columns and rows of tiles the board has.
#[derive(Resource)]
pub struct BoardSize {
    pub columns: u32,
    pub rows: u32,
}

/// One tile of the board. Column 0 is on the left and row 0 at the top.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tile {
    pub column: u32,
    pub row: u32,
}

/// Lays out the board when the game starts.
pub struct BoardPlugin;

impl Plugin for BoardPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}

/// Where the centre of a tile goes, so that the board as a whole is centred
/// on the origin.
pub fn tile_position(size: &BoardSize, tile: Tile) -> Vec2 {
    todo!()
}

/// Spawns one entity for every tile of the board, with its `Tile` and a
/// `Transform` that puts it at its position.
pub fn spawn_board(mut commands: Commands, size: Res<BoardSize>) {
    todo!()
}
