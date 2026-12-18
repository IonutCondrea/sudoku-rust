pub const SIZE: usize = 9;
const BOX_SIZE: usize = 3;

/// A 9x9 grid. Empty cells are `None`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Board {
    cells: [[Option<u8>; SIZE]; SIZE],
}

impl Board {
    pub fn empty() -> Self {
        Self {
            cells: [[None; SIZE]; SIZE],
        }
    }

    pub fn get(&self, row: usize, col: usize) -> Option<u8> {
        self.cells[row][col]
    }

    pub fn set(&mut self, row: usize, col: usize, value: Option<u8>) {
        self.cells[row][col] = value;
    }

    /// Checks if `digit` already appears in another cell of the same row, column or box.
    pub fn has_conflict(&self, row: usize, col: usize, digit: u8) -> bool {
        let box_row = row / BOX_SIZE * BOX_SIZE;
        let box_col = col / BOX_SIZE * BOX_SIZE;

        (0..SIZE).any(|i| {
            let in_box = (box_row + i / BOX_SIZE, box_col + i % BOX_SIZE);
            [(row, i), (i, col), in_box]
                .into_iter()
                .any(|(r, c)| (r, c) != (row, col) && self.cells[r][c] == Some(digit))
        })
    }

    /// The digits that can be placed in a cell without breaking the rules.
    pub fn candidates(&self, row: usize, col: usize) -> Vec<u8> {
        (1..=9)
            .filter(|&digit| !self.has_conflict(row, col, digit))
            .collect()
    }
}
