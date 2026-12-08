//! Count the neighbours, Pip's challenge for 14 December 2026.
//! The rules and hints: https://johannescleve.com/challenges/2026-12-14-count-the-neighbours/

use std::fmt;

/// A rectangle of cells, each alive or dead, stored row after row.
#[derive(Clone, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<bool>,
}

impl Grid {
    /// Reads a grid drawn in text, one row per line, where `#` is a live cell
    /// and `.` a dead one. Spaces around a row and empty lines are skipped.
    pub fn from_text(text: &str) -> Grid {
        let rows: Vec<&str> = text
            .lines()
            .map(str::trim)
            .filter(|row| !row.is_empty())
            .collect();
        let width = rows.first().map_or(0, |row| row.len());
        assert!(width > 0, "a grid needs at least one cell");
        assert!(
            rows.iter().all(|row| row.len() == width),
            "every row must be as wide as the first"
        );
        Grid {
            width,
            height: rows.len(),
            cells: rows.concat().chars().map(|cell| cell == '#').collect(),
        }
    }

    /// Whether the cell in column `x` of row `y` is alive.
    pub fn is_alive(&self, x: usize, y: usize) -> bool {
        self.cells[y * self.width + x]
    }

    /// How many of the eight cells around column `x` of row `y` are alive.
    /// Cells past the edge of the grid count as dead.
    pub fn live_neighbours(&self, x: usize, y: usize) -> usize {
        todo!()
    }

    /// The next generation, with the rules applied to every cell at once.
    pub fn step(&self) -> Grid {
        todo!()
    }
}

/// Prints the grid the way `from_text` reads it, so a failing test shows a picture.
impl fmt::Debug for Grid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in self.cells.chunks(self.width) {
            let line: String = row
                .iter()
                .map(|&alive| if alive { '#' } else { '.' })
                .collect();
            write!(f, "\n{line}")?;
        }
        Ok(())
    }
}
