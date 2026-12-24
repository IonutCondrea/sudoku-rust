mod board;
mod game;
mod generator;
mod ui;

fn main() {
    if let Err(error) = ui::run() {
        eprintln!("The game stopped because of an error: {error}");
    }
}
