//! Application state and input handling, independent of rendering.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::game::{Game, Status, SubmitError};
use crate::puzzle::Puzzle;

/// Which screen the app is currently showing.
pub enum Stage {
    /// Waiting for the puzzle to download.
    Loading,
    /// The puzzle could not be fetched; holds a human-readable reason.
    Error(String),
    /// The puzzle is loaded and playable.
    Ready { game: Game, id: u32, date: String },
}

/// Top-level application state.
pub struct App {
    pub stage: Stage,
    /// A transient hint shown to the player (e.g. "Not enough letters").
    pub flash: Option<String>,
    pub should_quit: bool,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        Self {
            stage: Stage::Loading,
            flash: None,
            should_quit: false,
        }
    }

    /// Transition out of the loading stage once the fetch completes.
    pub fn load_result(&mut self, result: Result<Puzzle, String>) {
        self.stage = match result {
            Ok(puzzle) => Stage::Ready {
                game: Game::new(&puzzle.solution),
                id: puzzle.id,
                date: puzzle.print_date,
            },
            Err(reason) => Stage::Error(reason),
        };
    }

    /// Handle a key press, updating state accordingly.
    pub fn handle_key(&mut self, key: KeyEvent) {
        // Ctrl+C always quits.
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.should_quit = true;
            return;
        }

        // Clear any transient hint as soon as the player does anything.
        self.flash = None;

        match &mut self.stage {
            Stage::Loading => {
                if matches!(key.code, KeyCode::Esc | KeyCode::Char('q')) {
                    self.should_quit = true;
                }
            }
            Stage::Error(_) => {
                // Any key dismisses the error screen.
                self.should_quit = true;
            }
            Stage::Ready { game, .. } => {
                let finished = game.status() != Status::Playing;
                match key.code {
                    KeyCode::Esc => self.should_quit = true,
                    // Once the game is over, 'q' quits; letters are ignored.
                    KeyCode::Char('q' | 'Q') if finished => self.should_quit = true,
                    KeyCode::Char(c) if c.is_ascii_alphabetic() => game.type_letter(c),
                    KeyCode::Backspace => game.backspace(),
                    KeyCode::Enter => match game.submit() {
                        Ok(_) | Err(SubmitError::GameOver) => {}
                        Err(SubmitError::Incomplete) => {
                            self.flash = Some("Not enough letters".to_string());
                        }
                    },
                    _ => {}
                }
            }
        }
    }
}
