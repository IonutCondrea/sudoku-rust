use rand::seq::SliceRandom;

use crate::board::{Board, SIZE};

/// Creates a full board that respects the rules.
pub fn generate_solution() -> Board {
    let mut solution = Board::empty();
    while !fill(&mut solution) {}
    solution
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
