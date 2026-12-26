use crate::board::{Board, SIZE};
use crate::generator::{Difficulty, Puzzle};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

pub struct Game {
    pub difficulty: Difficulty,
    puzzle: Puzzle,
    board: Board,
    cursor: (usize, usize),
}

impl Game {
    pub fn new(difficulty: Difficulty) -> Self {
        let puzzle = Puzzle::generate(difficulty);
        Self {
            difficulty,
            board: puzzle.start,
            puzzle,
            cursor: (SIZE / 2, SIZE / 2),
        }
    }

    pub fn value(&self, row: usize, col: usize) -> Option<u8> {
        self.board.get(row, col)
    }

    pub fn cursor(&self) -> (usize, usize) {
        self.cursor
    }

    /// Moves the cursor, wrapping around the edges of the board.
    pub fn move_cursor(&mut self, direction: Direction) {
        let (row, col) = self.cursor;
        self.cursor = match direction {
            Direction::Up => ((row + SIZE - 1) % SIZE, col),
            Direction::Down => ((row + 1) % SIZE, col),
            Direction::Left => (row, (col + SIZE - 1) % SIZE),
            Direction::Right => (row, (col + 1) % SIZE),
        };
    }

    /// True if the cell was part of the initial puzzle, so it cannot be changed.
    pub fn is_given(&self, row: usize, col: usize) -> bool {
        self.puzzle.start.get(row, col).is_some()
    }

    /// Writes a digit in the selected cell, or clears it when `value` is `None`.
    pub fn enter(&mut self, value: Option<u8>) {
        let (row, col) = self.cursor;
        if !self.is_given(row, col) && !self.is_solved() {
            self.board.set(row, col, value);
        }
    }

    /// True if the player wrote a digit that does not match the solution.
    pub fn is_wrong(&self, row: usize, col: usize) -> bool {
        let value = self.value(row, col);
        value.is_some() && value != self.puzzle.solution.get(row, col)
    }

    /// True if the digit in the cell is repeated in its row, column or box.
    pub fn is_in_conflict(&self, row: usize, col: usize) -> bool {
        self.value(row, col)
            .is_some_and(|digit| self.board.has_conflict(row, col, digit))
    }

    pub fn wrong_cells(&self) -> usize {
        (0..SIZE)
            .flat_map(|row| (0..SIZE).map(move |col| (row, col)))
            .filter(|&(row, col)| self.is_wrong(row, col))
            .count()
    }

    pub fn is_solved(&self) -> bool {
        self.board == self.puzzle.solution
    }
}
