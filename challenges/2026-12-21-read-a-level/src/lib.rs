//! Read a level, Pip's challenge for 21 December 2026.
//! The rules and hints: https://johannescleve.com/challenges/2026-12-21-read-a-level/

use std::str::FromStr;

/// What fills one square of a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Wall,
    Floor,
    Gem,
}

/// A level of a maze game.
#[derive(Debug, PartialEq, Eq)]
pub struct Level {
    pub width: usize,
    pub height: usize,
    /// The tiles, row after row, `width` to a row.
    pub tiles: Vec<Tile>,
    /// The column and row where the player starts, on a floor tile.
    pub start: (usize, usize),
}

/// What can be wrong with the text of a level. Columns and rows count from 0.
#[derive(Debug, PartialEq, Eq)]
pub enum LevelError {
    /// The text has no rows at all.
    Empty,
    /// This row isn't as long as the first one.
    UnevenRow { row: usize },
    /// This character isn't one of `#`, `.`, `*` and `@`.
    UnknownTile { found: char, x: usize, y: usize },
    /// No `@` shows where the player starts.
    NoStart,
    /// A second `@`, at this column and row.
    TwoStarts { second: (usize, usize) },
}

impl FromStr for Level {
    type Err = LevelError;

    /// Reads a level drawn in text, one row per line: `#` is a wall, `.` is
    /// floor, `*` is a gem and `@` is where the player starts. Spaces around a
    /// row and empty lines are skipped.
    fn from_str(text: &str) -> Result<Level, LevelError> {
        todo!()
    }
}

impl Level {
    /// The tile in column `x` of row `y`, or `None` past the edge.
    pub fn tile(&self, x: usize, y: usize) -> Option<Tile> {
        if x < self.width && y < self.height {
            Some(self.tiles[y * self.width + x])
        } else {
            None
        }
    }

    /// How many gems the level holds.
    pub fn gems(&self) -> usize {
        todo!()
    }
}
