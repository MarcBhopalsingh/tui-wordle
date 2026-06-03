//! Fetching the NYT Daily Wordle puzzle.

use std::time::Duration;

use chrono::Local;
use serde::Deserialize;

/// The today's-puzzle endpoint, parameterised by date (`yyyy-mm-dd`).
const PUZZLE_URL: &str = "https://www.nytimes.com/svc/wordle/v2";

/// A single day's Wordle puzzle as returned by the NYT service.
#[derive(Debug, Clone, Deserialize)]
pub struct Puzzle {
    /// The five-letter solution, lowercase.
    pub solution: String,
    /// The puzzle's publication date (`yyyy-mm-dd`).
    pub print_date: String,
    /// The sequential puzzle number ("Wordle #1109").
    pub id: u32,
}

/// Fetch today's puzzle from the NYT service.
///
/// The date is resolved from the local clock so the puzzle matches the one a
/// player would see on nytimes.com in their own timezone.
pub fn fetch_today() -> Result<Puzzle, String> {
    let date = Local::now().format("%Y-%m-%d");
    let url = format!("{PUZZLE_URL}/{date}.json");

    let response = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .user_agent("tui-wordle")
        .build()
        .get(&url)
        .call()
        .map_err(|err| match err {
            ureq::Error::Status(code, _) => {
                format!("the puzzle service responded with HTTP {code}")
            }
            ureq::Error::Transport(transport) => {
                format!("could not reach the puzzle service: {transport}")
            }
        })?;

    let mut puzzle: Puzzle = response
        .into_json()
        .map_err(|err| format!("could not parse the puzzle: {err}"))?;

    puzzle.solution = puzzle.solution.to_lowercase();
    Ok(puzzle)
}
