use std::io::{self, BufWriter, Write};
use std::time::Duration;

use crossterm::cursor::{Hide, MoveTo, MoveToNextLine, Show};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::style::{Color, ContentStyle, Print, PrintStyledContent, Stylize};
use crossterm::terminal::{
    self, BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate, EnterAlternateScreen,
    LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use crossterm::{execute, queue};

use crate::board::SIZE;
use crate::game::{Direction, Game};
use crate::generator::Difficulty;

const BOX_SIZE: usize = 3;
const MIN_WIDTH: u16 = 50;
const MIN_HEIGHT: u16 = 19;
/// How long to wait for a key before the timer is redrawn.
const REFRESH_INTERVAL: Duration = Duration::from_millis(250);

enum Screen {
    Menu { selected: usize },
    Playing(Box<Game>),
}

/// Prepares the terminal, runs the game and restores the terminal even if the game failed.
pub fn run() -> io::Result<()> {
    let mut out = BufWriter::new(io::stdout());
    enable_raw_mode()?;
    let result = execute!(out, EnterAlternateScreen, Hide).and_then(|()| main_loop(&mut out));
    let restored = execute!(out, Show, LeaveAlternateScreen).and(disable_raw_mode());
    result.and(restored)
}

fn main_loop(out: &mut impl Write) -> io::Result<()> {
    let mut screen = Some(Screen::Menu { selected: 0 });
    while let Some(current) = screen {
        draw(out, &current)?;
        if !event::poll(REFRESH_INTERVAL)? {
            screen = Some(current);
            continue;
        }
        screen = match event::read()? {
            Event::Key(key) if key.kind != KeyEventKind::Release => handle_key(current, key),
            _ => Some(current),
        };
    }
    Ok(())
}

/// Returns the screen to show next, or `None` if the player quits.
fn handle_key(screen: Screen, key: KeyEvent) -> Option<Screen> {
    if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
        return None;
    }
    match screen {
        Screen::Menu { selected } => handle_menu_key(selected, key.code),
        Screen::Playing(game) => handle_game_key(game, key.code),
    }
}

fn handle_menu_key(selected: usize, code: KeyCode) -> Option<Screen> {
    let count = Difficulty::ALL.len();
    let selected = match code {
        KeyCode::Char('q') | KeyCode::Esc => return None,
        KeyCode::Enter => {
            let game = Game::new(Difficulty::ALL[selected]);
            return Some(Screen::Playing(Box::new(game)));
        }
        KeyCode::Up | KeyCode::Char('w') => (selected + count - 1) % count,
        KeyCode::Down | KeyCode::Char('s') => (selected + 1) % count,
        _ => selected,
    };
    Some(Screen::Menu { selected })
}

fn handle_game_key(mut game: Box<Game>, code: KeyCode) -> Option<Screen> {
    match code {
        KeyCode::Char('q') | KeyCode::Esc => return None,
        KeyCode::Char('n') => return Some(Screen::Menu { selected: 0 }),
        KeyCode::Up | KeyCode::Char('w') => game.move_cursor(Direction::Up),
        KeyCode::Down | KeyCode::Char('s') => game.move_cursor(Direction::Down),
        KeyCode::Left | KeyCode::Char('a') => game.move_cursor(Direction::Left),
        KeyCode::Right | KeyCode::Char('d') => game.move_cursor(Direction::Right),
        KeyCode::Char('0' | ' ') | KeyCode::Backspace | KeyCode::Delete => game.enter(None),
        KeyCode::Char(c) => {
            if let Some(digit @ 1..=9) = c.to_digit(10) {
                game.enter(Some(digit as u8));
            }
        }
        _ => {}
    }
    Some(Screen::Playing(game))
}

fn draw(out: &mut impl Write, screen: &Screen) -> io::Result<()> {
    queue!(
        out,
        BeginSynchronizedUpdate,
        Clear(ClearType::All),
        MoveTo(0, 0)
    )?;
    let (width, height) = terminal::size()?;
    if width < MIN_WIDTH || height < MIN_HEIGHT {
        queue!(
            out,
            Print(format!(
                "Please resize to at least {MIN_WIDTH}x{MIN_HEIGHT}"
            ))
        )?;
    } else {
        match screen {
            Screen::Menu { selected } => draw_menu(out, *selected)?,
            Screen::Playing(game) => draw_game(out, game)?,
        }
    }
    queue!(out, EndSynchronizedUpdate)?;
    out.flush()
}

fn format_time(duration: Duration) -> String {
    let seconds = duration.as_secs();
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

fn draw_menu(out: &mut impl Write, selected: usize) -> io::Result<()> {
    queue!(
        out,
        PrintStyledContent("SUDOKU".bold()),
        MoveToNextLine(2),
        Print("Choose a difficulty:"),
        MoveToNextLine(1)
    )?;
    for (index, difficulty) in Difficulty::ALL.into_iter().enumerate() {
        let line = if index == selected {
            format!("> {}", difficulty.name()).cyan().bold()
        } else {
            format!("  {}", difficulty.name()).stylize()
        };
        queue!(out, PrintStyledContent(line), MoveToNextLine(1))?;
    }
    queue!(
        out,
        MoveToNextLine(1),
        Print("Up/Down: select   Enter: start   Q: quit")
    )
}

fn draw_game(out: &mut impl Write, game: &Game) -> io::Result<()> {
    queue!(
        out,
        PrintStyledContent("SUDOKU".bold()),
        Print(format!(
            "  {}  Time: {}",
            game.difficulty.name(),
            format_time(game.elapsed())
        )),
        MoveToNextLine(2)
    )?;
    draw_board(out, game)?;
    let message = if game.is_solved() {
        "Congratulations, you solved it!".to_string().green().bold()
    } else {
        match game.wrong_cells() {
            0 => String::new().stylize(),
            count => format!("Wrong cells: {count}").red(),
        }
    };
    queue!(
        out,
        PrintStyledContent(message),
        MoveToNextLine(1),
        Print("Arrows/WASD: move   1-9: write   0/Del: clear"),
        MoveToNextLine(1),
        Print("N: new game   Q: quit")
    )
}

fn draw_board(out: &mut impl Write, game: &Game) -> io::Result<()> {
    let line = "─".repeat(BOX_SIZE * 3);
    queue!(
        out,
        Print(format!("┌{line}┬{line}┬{line}┐")),
        MoveToNextLine(1)
    )?;
    for row in 0..SIZE {
        if row > 0 && row % BOX_SIZE == 0 {
            queue!(
                out,
                Print(format!("├{line}┼{line}┼{line}┤")),
                MoveToNextLine(1)
            )?;
        }
        for col in 0..SIZE {
            if col % BOX_SIZE == 0 {
                queue!(out, Print("│"))?;
            }
            let text = match game.value(row, col) {
                Some(digit) => format!(" {digit} "),
                None => " · ".to_string(),
            };
            queue!(
                out,
                PrintStyledContent(cell_style(game, row, col).apply(text))
            )?;
        }
        queue!(out, Print("│"), MoveToNextLine(1))?;
    }
    queue!(
        out,
        Print(format!("└{line}┴{line}┴{line}┘")),
        MoveToNextLine(1)
    )
}

fn cell_style(game: &Game, row: usize, col: usize) -> ContentStyle {
    let style = ContentStyle::new();
    let style = if game.is_wrong(row, col) {
        style.with(Color::White).on(Color::DarkRed)
    } else if game.is_in_conflict(row, col) {
        style.with(Color::Red).bold()
    } else if game.is_given(row, col) {
        style.bold()
    } else if game.value(row, col).is_some() {
        style.with(Color::Cyan)
    } else {
        style.with(Color::DarkGrey)
    };
    if game.cursor() == (row, col) {
        style.reverse()
    } else {
        style
    }
}
