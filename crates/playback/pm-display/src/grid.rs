//! The shape the columns stand in: a grid of cells, each cell a column.
//!
//! The columns used to be a count and a number of columns a row, two numbers that could not say
//! which of two shapes four columns stood in: a row of three with one under it, and a 2 × 2, were
//! both `columns = 4`. The grid says it by holding it. A [`Grid`] is the columns on each row,
//! from the top, and that is what the picker draws, what the stage lays out, and what a view
//! saves.
//!
//! A row is filled from the left, so there is no hole in a row and no empty row above a full one:
//! the columns are the cells in reading order, and a column's number is its place among them.
//! [`Grid::toggle`] keeps that true, which is what lets the picker be a plain toggle: a click
//! lights a cell, a click on a lit cell puts it out.

use crate::screen::Screen;

/// How many cells a side the grid has: three, so the columns it holds are at most
/// [`Screen::MAX_COLUMNS`], and every shape it offers is one the stage can draw.
pub const GRID_SIDE: u8 = 3;

/// The shape the columns stand in: how many columns are on each row, from the top.
///
/// Always [kept whole](Grid::whole): at least one row, no empty row, no row wider than
/// [`GRID_SIDE`], no more rows than that, and no more columns in all than
/// [`Screen::MAX_COLUMNS`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Grid {
    /// The columns on each row, from the top; the rows past [`Grid::rows`] are 0.
    rows: [u8; GRID_SIDE as usize],
    /// How many rows hold a column.
    used: u8,
}

impl Default for Grid {
    /// One column, alone on one row.
    fn default() -> Self {
        Self {
            rows: [1, 0, 0],
            used: 1,
        }
    }
}

impl Grid {
    /// The grid of the rows `rows`, kept whole: empty rows are closed up, a row wider than
    /// [`GRID_SIDE`] is cut to it, the rows past the third are dropped, and the columns past
    /// [`Screen::MAX_COLUMNS`] come off the last rows. An empty `rows` is [one
    /// column](Grid::default).
    #[must_use]
    pub fn new(rows: &[u8]) -> Self {
        let mut grid = Self {
            rows: [0; GRID_SIDE as usize],
            used: 0,
        };
        for &row in rows {
            let row = row.min(GRID_SIDE);
            if row == 0 || grid.used == GRID_SIDE {
                continue;
            }
            grid.rows[usize::from(grid.used)] = row;
            grid.used += 1;
        }
        grid.whole();
        grid
    }

    /// The grid `count` columns stand in with `across` of them on a row, the shape [the count and
    /// the columns a row](crate::parts::PartsView::columns) said before the grid was held: full
    /// rows of `across`, and a short last row where the count does not fill one. An `across` of 0
    /// is every column on one row, as far as the grid reaches.
    #[must_use]
    pub fn of(count: u8, across: u8) -> Self {
        let count = count.clamp(1, Screen::MAX_COLUMNS);
        // A width the grid cannot draw, 0 for one row among them, is the fewest rows that hold
        // the columns, their width shared evenly: they stay as wide as they can, and a count the
        // picker cannot draw is drawn as the nearest shape it can.
        let across = if across == 0 || across > GRID_SIDE || count.div_ceil(across) > GRID_SIDE {
            count.div_ceil(count.div_ceil(GRID_SIDE))
        } else {
            across
        };
        let mut rows = Vec::new();
        let mut left = count;
        while left > 0 {
            let row = left.min(across);
            rows.push(row);
            left -= row;
        }
        Self::new(&rows)
    }

    /// The columns on each row, from the top: as many as there are rows, none of them 0.
    #[must_use]
    pub fn rows(&self) -> &[u8] {
        &self.rows[..usize::from(self.used)]
    }

    /// How many columns there are in all: the cells that are lit.
    #[must_use]
    pub fn columns(&self) -> u8 {
        self.rows().iter().sum()
    }

    /// The widest row, which is how wide the shape is.
    #[must_use]
    pub fn across(&self) -> u8 {
        self.rows().iter().copied().max().unwrap_or(1)
    }

    /// Whether a column stands on the cell at `row` and `column`, both from 0.
    #[must_use]
    pub fn on(&self, (row, column): (u8, u8)) -> bool {
        self.rows()
            .get(usize::from(row))
            .is_some_and(|&row| column < row)
    }

    /// The grid with the cell at `row` and `column`, both from 0, turned the other way: a cell
    /// with no column on it lights, and a cell with one on it goes out.
    ///
    /// Lighting a cell fills its row out to it, since a row has no hole; a cell below the last
    /// row lands on the first row with nothing on it, since there is no empty row either. Putting
    /// a cell out takes the rest of its row with it, and the row itself where it was the first
    /// cell on it. The last column standing is never put out.
    #[must_use]
    pub fn toggle(&self, (row, column): (u8, u8)) -> Self {
        let mut rows: Vec<u8> = self.rows().to_vec();
        let column = column.min(GRID_SIDE - 1);
        if self.on((row, column)) {
            rows[usize::from(row)] = column;
        } else {
            // A row of its own for a cell below the last, and no further down than the next row:
            // the column lands on the first row with room, since an empty row is no shape.
            let row = usize::from(row).min(rows.len());
            if row == rows.len() {
                rows.push(column + 1);
            } else {
                rows[row] = column + 1;
            }
        }
        let grid = Self::new(&rows);
        if grid.columns() == 0 {
            Self::default()
        } else {
            grid
        }
    }

    /// The grid holding `columns` columns: the grid itself where it already holds them; where
    /// columns are added, each goes horizontally into the last row with room before starting a new
    /// row below; where columns are removed, they come off the last row first.
    #[must_use]
    pub fn holding(self, columns: u8) -> Self {
        let columns = columns.clamp(1, Screen::MAX_COLUMNS);
        if self.columns() == columns {
            return self;
        }
        let mut rows: Vec<u8> = self.rows().to_vec();
        let mut have = self.columns();
        while have < columns {
            if let Some(row) = rows.iter_mut().rev().find(|row| **row < GRID_SIDE) {
                *row += 1;
            } else {
                rows.push(1);
            }
            have += 1;
        }
        while have > columns {
            if let Some(last) = rows.last_mut() {
                *last -= 1;
                if *last == 0 {
                    rows.pop();
                }
            }
            have -= 1;
        }
        Self::new(&rows)
    }

    /// Keeps the grid whole: closes up an empty row, and takes the columns past
    /// [`Screen::MAX_COLUMNS`] off the last rows.
    fn whole(&mut self) {
        let mut rows = [0; GRID_SIDE as usize];
        let mut used = 0;
        let mut left = Screen::MAX_COLUMNS;
        for row in self.rows {
            let row = row.min(left);
            if row == 0 {
                continue;
            }
            rows[usize::from(used)] = row;
            used += 1;
            left -= row;
        }
        if used == 0 {
            (rows[0], used) = (1, 1);
        }
        (self.rows, self.used) = (rows, used);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grid_is_the_columns_on_each_row() {
        let grid = Grid::new(&[3, 2]);
        assert_eq!(grid.rows(), [3, 2]);
        assert_eq!(grid.columns(), 5);
        assert_eq!(grid.across(), 3);
        assert!(grid.on((0, 2)), "the third of the first row");
        assert!(!grid.on((1, 2)), "the last row is short");
        assert!(!grid.on((2, 0)), "there is no third row");
    }

    #[test]
    fn a_grid_is_kept_whole() {
        assert_eq!(Grid::new(&[]).rows(), [1], "a grid holds a column");
        assert_eq!(
            Grid::new(&[2, 0, 2]).rows(),
            [2, 2],
            "an empty row closes up"
        );
        assert_eq!(Grid::new(&[4, 1]).rows(), [3, 1], "a row holds three");
        assert_eq!(
            Grid::new(&[3, 3, 3, 3]).rows(),
            [3, 3, 3],
            "there is no fourth row"
        );
        assert_eq!(
            Grid::new(&[3, 3, 3]).columns(),
            Screen::MAX_COLUMNS,
            "the grid is the nine columns there can be"
        );
    }

    #[test]
    fn the_count_and_the_columns_a_row_become_a_grid() {
        assert_eq!(Grid::of(4, 2).rows(), [2, 2]);
        assert_eq!(Grid::of(5, 3).rows(), [3, 2], "a short last row");
        assert_eq!(Grid::of(3, 0).rows(), [3], "0 is one row");
        assert_eq!(Grid::of(4, 0).rows(), [2, 2], "as far as a row reaches");
        assert_eq!(Grid::of(9, 0).rows(), [3, 3, 3]);
        assert_eq!(
            Grid::of(4, 1).rows(),
            [2, 2],
            "four rows of one are three rows at most"
        );
        assert_eq!(Grid::of(0, 0).rows(), [1], "there is always a column");
    }

    #[test]
    fn a_grid_is_made_to_hold_the_columns_there_are() {
        assert_eq!(
            Grid::default().holding(2).rows(),
            [2],
            "adding a column goes horizontal first"
        );
        assert_eq!(Grid::new(&[2]).holding(3).rows(), [3]);
        let grid = Grid::new(&[2, 2]);
        assert_eq!(grid.holding(4), grid, "the shape it already holds");
        assert_eq!(
            grid.holding(5).rows(),
            [2, 3],
            "a column added goes horizontal on the last row with room"
        );
        assert_eq!(
            Grid::new(&[1, 3]).holding(5).rows(),
            [2, 3],
            "when the last row is full, an earlier row with room takes it before starting a new row"
        );
        assert_eq!(grid.holding(3).rows(), [2, 1]);
        assert_eq!(
            Grid::new(&[3]).holding(4).rows(),
            [3, 1],
            "a column added to a full row of three stands under it"
        );
        assert_eq!(
            Grid::new(&[1, 1, 1]).holding(4).rows(),
            [1, 1, 2],
            "adding to a vertical stack widens it horizontally"
        );
    }

    #[test]
    fn a_click_lights_a_cell_and_a_click_on_a_lit_one_puts_it_out() {
        let two_by_two = Grid::new(&[2, 2]);
        assert_eq!(
            two_by_two.toggle((0, 2)).rows(),
            [3, 2],
            "the cell beside the first row joins it: five columns, not a shape of its own"
        );
        assert_eq!(
            two_by_two.toggle((1, 1)).rows(),
            [2, 1],
            "a lit cell goes out, and the four columns are three"
        );
        assert_eq!(
            Grid::new(&[2, 1]).toggle((1, 1)).rows(),
            [2, 2],
            "and lighting it again brings it back"
        );
        assert_eq!(
            two_by_two.toggle((1, 0)).rows(),
            [2],
            "the first cell on a row takes the row with it"
        );
        assert_eq!(
            two_by_two.toggle((2, 0)).rows(),
            [2, 2, 1],
            "a row of its own under the last"
        );
        assert_eq!(
            Grid::new(&[2]).toggle((2, 1)).rows(),
            [2, 2],
            "a cell below the rows lands on the first row with room"
        );
        assert_eq!(
            Grid::default().toggle((0, 0)).rows(),
            [1],
            "the last column standing is never put out"
        );
    }

    #[test]
    fn putting_a_cell_out_leaves_no_hole_behind_it() {
        assert_eq!(
            Grid::new(&[3, 3, 3]).toggle((1, 1)).rows(),
            [3, 1, 3],
            "the rest of the row comes off with it, and the rows under it stay"
        );
        assert_eq!(
            Grid::new(&[3, 3]).toggle((0, 0)).rows(),
            [3],
            "a first row put out is the row under it"
        );
    }
}
