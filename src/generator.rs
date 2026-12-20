use rand::seq::SliceRandom;

use crate::board::{Board, SIZE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];

    pub fn name(self) -> &'static str {
        match self {
            Difficulty::Easy => "Easy",
            Difficulty::Medium => "Medium",
            Difficulty::Hard => "Hard",
        }
    }

    /// How many cells are already filled in when the game starts.
    fn clues(self) -> usize {
        match self {
            Difficulty::Easy => 42,
            Difficulty::Medium => 34,
            Difficulty::Hard => 27,
        }
    }
}

pub struct Puzzle {
    pub start: Board,
    pub solution: Board,
}

impl Puzzle {
    pub fn generate(difficulty: Difficulty) -> Self {
        // Some solutions cannot be reduced to the wanted number of clues
        // while staying unique, so we try again with another one.
        loop {
            let mut solution = Board::empty();
            if !fill(&mut solution) {
                continue;
            }
            if let Some(start) = remove_cells(&solution, difficulty.clues()) {
                return Self { start, solution };
            }
        }
    }
}

/// Returns the empty cell with the fewest candidates, or `None` if the board is full.
fn most_constrained_cell(board: &Board) -> Option<(usize, usize, Vec<u8>)> {
    let mut best: Option<(usize, usize, Vec<u8>)> = None;
    for row in 0..SIZE {
        for col in 0..SIZE {
            if board.get(row, col).is_some() {
                continue;
            }
            let candidates = board.candidates(row, col);
            let is_better = match &best {
                Some((_, _, current)) => candidates.len() < current.len(),
                None => true,
            };
            if is_better {
                best = Some((row, col, candidates));
            }
        }
    }
    best
}

/// Completes the board with random digits using backtracking.
fn fill(board: &mut Board) -> bool {
    let Some((row, col, mut candidates)) = most_constrained_cell(board) else {
        return true;
    };
    candidates.shuffle(&mut rand::rng());
    for digit in candidates {
        board.set(row, col, Some(digit));
        if fill(board) {
            return true;
        }
    }
    board.set(row, col, None);
    false
}

/// Counts the solutions of a board, stopping as soon as `limit` is reached.
fn count_solutions(board: &mut Board, limit: usize) -> usize {
    let Some((row, col, candidates)) = most_constrained_cell(board) else {
        return 1;
    };
    let mut total = 0;
    for digit in candidates {
        board.set(row, col, Some(digit));
        total += count_solutions(board, limit - total);
        if total >= limit {
            break;
        }
    }
    board.set(row, col, None);
    total
}

/// Removes cells in random order, keeping only the removals that leave a single solution.
fn remove_cells(solution: &Board, clues: usize) -> Option<Board> {
    let mut positions: Vec<(usize, usize)> = (0..SIZE)
        .flat_map(|row| (0..SIZE).map(move |col| (row, col)))
        .collect();
    positions.shuffle(&mut rand::rng());

    let mut board = *solution;
    let mut filled = SIZE * SIZE;
    for (row, col) in positions {
        if filled == clues {
            break;
        }
        let digit = board.get(row, col);
        board.set(row, col, None);
        if count_solutions(&mut board, 2) == 1 {
            filled -= 1;
        } else {
            board.set(row, col, digit);
        }
    }
    (filled == clues).then_some(board)
}
