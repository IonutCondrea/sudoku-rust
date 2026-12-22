mod board;
mod game;
mod generator;

use board::SIZE;
use generator::{Difficulty, Puzzle};

fn main() {
    for difficulty in Difficulty::ALL {
        println!("{}", difficulty.name());
        let puzzle = Puzzle::generate(difficulty);
        for row in 0..SIZE {
            for col in 0..SIZE {
                match puzzle.start.get(row, col) {
                    Some(digit) => print!("{digit} "),
                    None => print!(". "),
                }
            }
            println!();
        }
    }
}
