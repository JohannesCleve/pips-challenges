//! Count the mines, Pip's challenge for 18 December 2026.
//! The rules and hints: https://johannescleve.com/challenges/2026-12-18-count-the-mines/

use bevy::prelude::*;

/// Where a tile is on the field. Column 0 is on the left and row 0 at the top.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tile {
    pub column: u32,
    pub row: u32,
}

/// Marks a tile that hides a mine.
#[derive(Component)]
pub struct Mine;

/// The number a safe tile shows: how many of its neighbours hide a mine.
#[derive(Component)]
pub struct Hint(pub u8);

/// Gives every safe tile its hint when the game starts.
pub struct MinesPlugin;

impl Plugin for MinesPlugin {
    fn build(&self, app: &mut App) {
        todo!()
    }
}

/// Whether `a` and `b` are neighbours: two different tiles that touch at a
/// side or at a corner.
pub fn is_neighbour(a: Tile, b: Tile) -> bool {
    todo!()
}

/// Adds a `Hint` to every tile without a mine, with how many of its
/// neighbours have one.
pub fn add_hints(
    mut commands: Commands,
    tiles: Query<(Entity, &Tile), Without<Mine>>,
    mines: Query<&Tile, With<Mine>>,
) {
    todo!()
}
