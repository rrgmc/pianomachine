//! The shape the lanes stand in: a grid of cells, each cell a lane.
//!
//! The lanes used to be a count and a number of lanes a row, two numbers that could not say
//! which of two shapes four lanes stood in: a row of three with one under it, and a 2 × 2, were
//! both `lanes = 4`. The grid says it by holding it. A [`Grid`] is the lanes on each row,
//! from the top, and that is what the picker draws, what the stage lays out, and what a view
//! saves.
//!
//! A row is filled from the left, so there is no hole in a row and no empty row above a full one:
//! the lanes are the cells in reading order, and a lane's number is its place among them.
//! [`Grid::toggle`] keeps that true, which is what lets the picker be a plain toggle: a click
//! lights a cell, a click on a lit cell puts it out.
//!
//! A grid also holds how tall each row is drawn: [its share](Grid::shares) of the height, in
//! percent. Rows share it evenly until the player says otherwise, dragging the room between two
//! rows or stepping a row's share in the picker, and a view saves the shares with the shape. A
//! change to how many rows there are puts them back to even, since the shares were for rows that
//! are no longer the same.
//!
//! And it holds whether its lanes are [equal boxes](Grid::equal): each as wide as a cell of the
//! widest row, its keys fitted inside, rather than as wide as its keys ask, so no lane changes
//! width as its keys do. A view saves that with the shape too.

use crate::screen::Screen;

/// How many cells a side the grid has: three, so the lanes it holds are at most
/// [`Screen::MAX_LANES`], and every shape it offers is one the stage can draw.
pub const GRID_SIDE: u8 = 3;

/// The least share of the height a row of lanes keeps, in percent: a row thinner than that has
/// no room left for its notes to fall in.
pub const MIN_SHARE: u8 = 10;

/// How far a press of the picker's stepper moves a row's share, in percent.
pub const SHARE_STEP: u8 = 5;

/// The shape the lanes stand in: how many lanes are on each row, from the top.
///
/// Always [kept whole](Grid::whole): at least one row, no empty row, no row wider than
/// [`GRID_SIDE`], no more rows than that, and no more lanes in all than
/// [`Screen::MAX_LANES`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Grid {
    /// The lanes on each row, from the top; the rows past [`Grid::rows`] are 0.
    rows: [u8; GRID_SIDE as usize],
    /// How many rows hold a lane.
    used: u8,
    /// Each row's share of the height, in percent, from the top: summing to 100 over the rows,
    /// none under [`MIN_SHARE`]; all 0 while the rows share it evenly, which is how a grid starts.
    shares: [u8; GRID_SIDE as usize],
    /// Whether every lane is a box of the same width, its keys fitted inside: see
    /// [`Grid::equal`].
    equal: bool,
}

impl Default for Grid {
    /// One lane, alone on one row.
    fn default() -> Self {
        Self {
            rows: [1, 0, 0],
            used: 1,
            shares: [0; GRID_SIDE as usize],
            equal: false,
        }
    }
}

impl Grid {
    /// The grid of the rows `rows`, kept whole: empty rows are closed up, a row wider than
    /// [`GRID_SIDE`] is cut to it, the rows past the third are dropped, and the lanes past
    /// [`Screen::MAX_LANES`] come off the last rows. An empty `rows` is [one
    /// lane](Grid::default).
    #[must_use]
    pub fn new(rows: &[u8]) -> Self {
        let mut grid = Self {
            rows: [0; GRID_SIDE as usize],
            used: 0,
            shares: [0; GRID_SIDE as usize],
            equal: false,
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

    /// The grid `count` lanes stand in with `across` of them on a row, the shape [the count and
    /// the lanes a row](crate::parts::PartsView::lanes) said before the grid was held: full
    /// rows of `across`, and a short last row where the count does not fill one. An `across` of 0
    /// is every lane on one row, as far as the grid reaches.
    #[must_use]
    pub fn of(count: u8, across: u8) -> Self {
        let count = count.clamp(1, Screen::MAX_LANES);
        // A width the grid cannot draw, 0 for one row among them, is the fewest rows that hold
        // the lanes, their width shared evenly: they stay as wide as they can, and a count the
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

    /// The lanes on each row, from the top: as many as there are rows, none of them 0.
    #[must_use]
    pub fn rows(&self) -> &[u8] {
        &self.rows[..usize::from(self.used)]
    }

    /// How many lanes there are in all: the cells that are lit.
    #[must_use]
    pub fn lanes(&self) -> u8 {
        self.rows().iter().sum()
    }

    /// The widest row, which is how wide the shape is.
    #[must_use]
    pub fn across(&self) -> u8 {
        self.rows().iter().copied().max().unwrap_or(1)
    }

    /// Whether a lane stands on the cell at `row` and `col`, both from 0.
    #[must_use]
    pub fn on(&self, (row, col): (u8, u8)) -> bool {
        self.rows()
            .get(usize::from(row))
            .is_some_and(|&row| col < row)
    }

    /// The grid with the cell at `row` and `col`, both from 0, turned the other way: a cell
    /// with no lane on it lights, and a cell with one on it goes out.
    ///
    /// Lighting a cell fills its row out to it, since a row has no hole; a cell below the last
    /// row lands on the first row with nothing on it, since there is no empty row either. Putting
    /// a cell out takes the rest of its row with it, and the row itself where it was the first
    /// cell on it. The last lane standing is never put out.
    #[must_use]
    pub fn toggle(&self, (row, col): (u8, u8)) -> Self {
        let mut rows: Vec<u8> = self.rows().to_vec();
        let col = col.min(GRID_SIDE - 1);
        if self.on((row, col)) {
            rows[usize::from(row)] = col;
        } else {
            // A row of its own for a cell below the last, and no further down than the next row:
            // the lane lands on the first row with room, since an empty row is no shape.
            let row = usize::from(row).min(rows.len());
            if row == rows.len() {
                rows.push(col + 1);
            } else {
                rows[row] = col + 1;
            }
        }
        let grid = Self::new(&rows).sharing_as(self);
        if grid.lanes() == 0 {
            Self::default()
        } else {
            grid
        }
    }

    /// The grid holding `lanes` lanes: the grid itself where it already holds them; where
    /// lanes are added, each goes horizontally into the last row with room before starting a new
    /// row below; where lanes are removed, they come off the last row first.
    #[must_use]
    pub fn holding(self, lanes: u8) -> Self {
        let lanes = lanes.clamp(1, Screen::MAX_LANES);
        if self.lanes() == lanes {
            return self;
        }
        let mut rows: Vec<u8> = self.rows().to_vec();
        let mut have = self.lanes();
        while have < lanes {
            if let Some(row) = rows.iter_mut().rev().find(|row| **row < GRID_SIDE) {
                *row += 1;
            } else {
                rows.push(1);
            }
            have += 1;
        }
        while have > lanes {
            if let Some(last) = rows.last_mut() {
                *last -= 1;
                if *last == 0 {
                    rows.pop();
                }
            }
            have -= 1;
        }
        Self::new(&rows).sharing_as(&self)
    }

    /// The grid with `other`'s shares of the height, where the two have as many rows, and its
    /// [equal boxes](Grid::equal): a shape changed within its rows keeps how tall they are drawn,
    /// and one that gained or lost a row shares the height evenly again.
    fn sharing_as(mut self, other: &Self) -> Self {
        if self.used == other.used {
            self.shares = other.shares;
        }
        self.equal = other.equal;
        self
    }

    /// Whether every lane is a box of the same width, as the boxes of All parts as a grid are:
    /// as wide as a cell of [the widest row](Grid::across), its keys fitted inside however few or
    /// many they are, so a lane keeps its width while auto-fit changes its keys. Off, a lane is as
    /// wide as its keys ask, every white key as wide as on the other lanes.
    #[must_use]
    pub fn equal(&self) -> bool {
        self.equal
    }

    /// The grid with its lanes [equal boxes](Grid::equal), or not.
    #[must_use]
    pub fn with_equal(mut self, equal: bool) -> Self {
        self.equal = equal;
        self
    }

    /// The grid with its rows drawn `shares` of the height, in percent from the top, as a view or
    /// the settings saved them. They are made to sum to 100 with none under [`MIN_SHARE`]; a list
    /// that is empty, holds a 0, or is not one share a row, is even.
    #[must_use]
    pub fn with_shares(mut self, shares: &[u8]) -> Self {
        self.shares = [0; GRID_SIDE as usize];
        if shares.len() != usize::from(self.used) || shares.contains(&0) {
            return self;
        }
        let parts: Vec<f32> = shares.iter().map(|&s| f32::from(s)).collect();
        self.share_out(&parts);
        self
    }

    /// The rows' shares of the height as saved: in percent from the top, or empty while they
    /// share it evenly.
    #[must_use]
    pub fn saved_shares(&self) -> Vec<u8> {
        if self.even() {
            Vec::new()
        } else {
            self.shares[..usize::from(self.used)].to_vec()
        }
    }

    /// Whether the rows share the height evenly.
    #[must_use]
    pub fn even(&self) -> bool {
        self.shares.iter().all(|&s| s == 0)
    }

    /// Each row's share of the height in percent, from the top, as the picker says it: even
    /// rows are a hundred shared out, the last taking what does not divide.
    #[must_use]
    pub fn shares(&self) -> Vec<u8> {
        let used = usize::from(self.used);
        if !self.even() {
            return self.shares[..used].to_vec();
        }
        let each = 100 / self.used;
        let mut shares = vec![each; used];
        shares[used - 1] = 100 - each * (self.used - 1);
        shares
    }

    /// Each row's part of the height, from the top: fractions summing to 1.
    #[must_use]
    pub fn fractions(&self) -> Vec<f32> {
        let used = usize::from(self.used);
        if self.even() {
            return vec![1.0 / used as f32; used];
        }
        self.shares[..used]
            .iter()
            .map(|&s| f32::from(s) / 100.0)
            .collect()
    }

    /// The grid with `row`'s share of the height, from 0, moved by `delta` percent, as far as
    /// [`MIN_SHARE`] lets it and the other rows; the others give or take what it moved in
    /// proportion to their own shares.
    #[must_use]
    pub fn step_share(mut self, row: usize, delta: i16) -> Self {
        let used = usize::from(self.used);
        if used < 2 || row >= used {
            return self;
        }
        let shares: Vec<f32> = self.shares().iter().map(|&s| f32::from(s)).collect();
        let most = 100.0 - f32::from(MIN_SHARE) * (used - 1) as f32;
        let mine = (shares[row] + f32::from(delta)).clamp(f32::from(MIN_SHARE), most);
        let others: f32 = shares.iter().sum::<f32>() - shares[row];
        let rest = 100.0 - mine;
        let parts: Vec<f32> = shares
            .iter()
            .enumerate()
            .map(|(r, &s)| if r == row { mine } else { s / others * rest })
            .collect();
        self.share_out(&parts);
        self
    }

    /// The grid with the room between rows `divider` and `divider + 1`, from 0, moved to `at`
    /// of the way down the two of them (0 their top, 1 their foot), as dragging it does: the two
    /// share what they had between them, each keeping [`MIN_SHARE`], and the other rows stay.
    #[must_use]
    pub fn with_divider(mut self, divider: usize, at: f32) -> Self {
        let used = usize::from(self.used);
        if divider + 1 >= used || !at.is_finite() {
            return self;
        }
        let mut parts: Vec<f32> = self.shares().iter().map(|&s| f32::from(s)).collect();
        let pair = parts[divider] + parts[divider + 1];
        let least = f32::from(MIN_SHARE);
        let top = (pair * at).clamp(least, (pair - least).max(least));
        parts[divider] = top;
        parts[divider + 1] = pair - top;
        self.share_out(&parts);
        self
    }

    /// Sets the shares from `parts`, one a row in any unit: scaled to percent, kept to
    /// [`MIN_SHARE`], rounded, and evened out where every row comes to the same share give or
    /// take the rounding.
    fn share_out(&mut self, parts: &[f32]) {
        let used = usize::from(self.used);
        self.shares = [0; GRID_SIDE as usize];
        let sum: f32 = parts.iter().sum();
        if used < 2 || parts.len() != used || sum <= 0.0 {
            return;
        }
        let least = f32::from(MIN_SHARE);
        let mut shares: Vec<f32> = parts
            .iter()
            .map(|&p| (p / sum * 100.0).max(least))
            .collect();
        // Rows lifted to the least are paid for by the others, in proportion.
        let over: f32 = shares.iter().sum::<f32>() - 100.0;
        if over > 0.0 {
            let room: f32 = shares.iter().map(|&s| s - least).sum();
            if room > 0.0 {
                for s in &mut shares {
                    *s -= (*s - least) / room * over;
                }
            }
        }
        let mut rounded: Vec<i16> = shares.iter().map(|&s| s.round() as i16).collect();
        let off = 100 - rounded.iter().sum::<i16>();
        if let Some(widest) = (0..used).max_by_key(|&r| rounded[r]) {
            rounded[widest] += off;
        }
        let (low, high) = (
            rounded.iter().copied().min().unwrap_or(0),
            rounded.iter().copied().max().unwrap_or(0),
        );
        if high - low <= 1 {
            return;
        }
        for (slot, &share) in self.shares.iter_mut().zip(&rounded) {
            *slot = share.clamp(0, 100) as u8;
        }
    }

    /// Keeps the grid whole: closes up an empty row, and takes the lanes past
    /// [`Screen::MAX_LANES`] off the last rows.
    fn whole(&mut self) {
        let mut rows = [0; GRID_SIDE as usize];
        let mut used = 0;
        let mut left = Screen::MAX_LANES;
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
    fn a_grid_is_the_lanes_on_each_row() {
        let grid = Grid::new(&[3, 2]);
        assert_eq!(grid.rows(), [3, 2]);
        assert_eq!(grid.lanes(), 5);
        assert_eq!(grid.across(), 3);
        assert!(grid.on((0, 2)), "the third of the first row");
        assert!(!grid.on((1, 2)), "the last row is short");
        assert!(!grid.on((2, 0)), "there is no third row");
    }

    #[test]
    fn a_grid_is_kept_whole() {
        assert_eq!(Grid::new(&[]).rows(), [1], "a grid holds a lane");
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
            Grid::new(&[3, 3, 3]).lanes(),
            Screen::MAX_LANES,
            "the grid is the nine lanes there can be"
        );
    }

    #[test]
    fn the_count_and_the_lanes_a_row_become_a_grid() {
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
        assert_eq!(Grid::of(0, 0).rows(), [1], "there is always a lane");
    }

    #[test]
    fn a_grid_is_made_to_hold_the_lanes_there_are() {
        assert_eq!(
            Grid::default().holding(2).rows(),
            [2],
            "adding a lane goes horizontal first"
        );
        assert_eq!(Grid::new(&[2]).holding(3).rows(), [3]);
        let grid = Grid::new(&[2, 2]);
        assert_eq!(grid.holding(4), grid, "the shape it already holds");
        assert_eq!(
            grid.holding(5).rows(),
            [2, 3],
            "a lane added goes horizontal on the last row with room"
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
            "a lane added to a full row of three stands under it"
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
            "the cell beside the first row joins it: five lanes, not a shape of its own"
        );
        assert_eq!(
            two_by_two.toggle((1, 1)).rows(),
            [2, 1],
            "a lit cell goes out, and the four lanes are three"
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
            "the last lane standing is never put out"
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

    #[test]
    fn rows_share_the_height_evenly_until_told_otherwise() {
        let grid = Grid::new(&[2, 2, 1]);
        assert!(grid.even());
        assert_eq!(
            grid.shares(),
            [33, 33, 34],
            "the last takes what does not divide"
        );
        assert!(grid.saved_shares().is_empty(), "even is saved as nothing");
        let tall = grid.with_shares(&[50, 25, 25]);
        assert_eq!(tall.saved_shares(), [50, 25, 25]);
        assert_eq!(tall.fractions(), [0.5, 0.25, 0.25]);
        assert_ne!(
            tall, grid,
            "the shares are part of the shape a view compares"
        );
        assert!(
            grid.with_shares(&[33, 33, 34]).even(),
            "shares even give or take the rounding are even"
        );
        assert!(grid.with_shares(&[50, 50]).even(), "a share a row, or none");
        assert!(grid.with_shares(&[50, 0, 50]).even());
        assert_eq!(
            grid.with_shares(&[2, 1, 1]).saved_shares(),
            [50, 25, 25],
            "scaled to percent"
        );
        assert_eq!(
            grid.with_shares(&[98, 1, 1]).saved_shares(),
            [80, 10, 10],
            "no row under the least"
        );
    }

    #[test]
    fn a_row_steps_its_share_and_the_others_make_room() {
        let grid = Grid::new(&[3, 3, 3]);
        assert_eq!(grid.step_share(0, 5).shares(), [38, 31, 31]);
        let short = Grid::new(&[3, 3]).step_share(1, -5);
        assert_eq!(short.shares(), [55, 45]);
        assert_eq!(
            Grid::new(&[3, 3]).step_share(0, 100).shares(),
            [90, 10],
            "the other keeps the least"
        );
        assert!(
            short.step_share(1, 5).even(),
            "and stepped back it is even again"
        );
        assert!(
            Grid::new(&[3]).step_share(0, 5).even(),
            "one row is all of it"
        );
    }

    #[test]
    fn dragging_the_room_between_two_rows_moves_only_those_two() {
        let grid = Grid::new(&[3, 3, 3]).with_shares(&[40, 30, 30]);
        assert_eq!(grid.with_divider(1, 0.25).shares(), [40, 15, 45]);
        assert_eq!(
            grid.with_divider(0, 0.0).shares(),
            [10, 60, 30],
            "a row dragged shut keeps the least"
        );
        assert_eq!(grid.with_divider(2, 0.5), grid, "there is no fourth row");
    }

    #[test]
    fn equal_boxes_stay_through_any_change_of_shape() {
        let grid = Grid::new(&[2, 2]).with_equal(true);
        assert!(grid.equal());
        assert!(!Grid::new(&[2, 2]).equal(), "off at first");
        assert_ne!(grid, Grid::new(&[2, 2]), "a view tells the two apart");
        assert!(grid.holding(7).equal(), "a row more");
        assert!(grid.toggle((1, 0)).equal(), "a row less");
        assert!(grid.with_shares(&[60, 40]).equal());
    }

    #[test]
    fn a_shape_keeps_its_shares_while_it_keeps_its_rows() {
        let grid = Grid::new(&[2, 2]).with_shares(&[70, 30]);
        assert_eq!(
            grid.holding(3).saved_shares(),
            [70, 30],
            "a lane off the last row"
        );
        assert_eq!(grid.toggle((0, 2)).saved_shares(), [70, 30]);
        assert!(grid.holding(7).even(), "a row more is even again");
        assert!(grid.toggle((1, 0)).even(), "and a row less");
    }
}
