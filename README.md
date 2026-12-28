# Sudoku

A Sudoku game for the terminal, written in Rust.

- random 9x9 puzzles, each with exactly one solution
- three difficulties: Easy (42 clues), Medium (34) and Hard (27)
- wrong digits and conflicts are highlighted immediately
- a timer that stops when the puzzle is solved

## Running

```
cargo run
```

The terminal must be at least 50 columns wide and 19 rows high.

## Controls

| Key | Action |
| --- | --- |
| Arrows / WASD | move (up and down also work in the menu) |
| Enter | start the selected difficulty |
| 1-9 | write a digit |
| 0 / Space / Backspace / Delete | clear the cell |
| N | back to the menu, for a new game |
| Q / Esc | quit |
