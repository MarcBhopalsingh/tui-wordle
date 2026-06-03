//! A terminal UI for playing the NYT Daily Wordle.

mod app;
mod game;
mod puzzle;
mod ui;

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Duration;

use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;

use crate::app::{App, Stage};
use crate::puzzle::Puzzle;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let result = ratatui::run(run);
    result?;
    Ok(())
}

/// The main event loop. The puzzle is fetched on a background thread so the UI
/// can paint a loading screen and stay responsive (e.g. to quit) while waiting.
fn run(terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
    let mut app = App::new();
    let puzzle_rx = spawn_fetch();

    while !app.should_quit {
        terminal.draw(|frame| ui::render(frame, &app))?;

        if matches!(app.stage, Stage::Loading)
            && let Some(result) = poll_puzzle(&puzzle_rx)
        {
            app.load_result(result);
        }

        // Poll so the loading screen can update without a key press.
        if event::poll(Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
            && key.is_press()
        {
            app.handle_key(key);
        }
    }

    Ok(())
}

/// Spawn a thread that fetches today's puzzle and reports the outcome once.
fn spawn_fetch() -> Receiver<Result<Puzzle, String>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(puzzle::fetch_today());
    });
    rx
}

/// Check whether the fetch has finished, without blocking.
fn poll_puzzle(rx: &Receiver<Result<Puzzle, String>>) -> Option<Result<Puzzle, String>> {
    match rx.try_recv() {
        Ok(result) => Some(result),
        Err(TryRecvError::Empty) => None,
        // The sender hung up without a value; surface it as an error once.
        Err(TryRecvError::Disconnected) => {
            Some(Err("the puzzle download was interrupted".to_string()))
        }
    }
}
