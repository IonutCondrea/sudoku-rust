mod board;
mod generator;

use board::SIZE;

fn main() {
    let solution = generator::generate_solution();
    for row in 0..SIZE {
        for col in 0..SIZE {
            match solution.get(row, col) {
                Some(digit) => print!("{digit} "),
                None => print!(". "),
            }
        }
        println!();
    }
}
