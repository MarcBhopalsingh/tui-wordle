//! Pure Wordle game logic: state, guess submission, and feedback scoring.
//!
//! This module has no knowledge of the terminal or the network, which keeps the
//! scoring rules easy to unit-test.

use std::collections::HashMap;

/// The number of guesses a player is allowed.
pub const MAX_GUESSES: usize = 6;
/// The length of every guess and of the solution.
pub const WORD_LEN: usize = 5;

/// The feedback for a single letter of a submitted guess.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LetterState {
    /// Right letter, right position.
    Correct,
    /// Right letter, wrong position.
    Present,
    /// Letter not in the word (accounting for duplicates).
    Absent,
}

/// A scored guess: the letters and the feedback for each of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guess {
    pub letters: [char; WORD_LEN],
    pub feedback: [LetterState; WORD_LEN],
}

/// Whether the game is still in progress or has finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Playing,
    Won,
    Lost,
}

/// A Wordle game in progress for a single solution.
#[derive(Debug, Clone)]
pub struct Game {
    solution: [char; WORD_LEN],
    guesses: Vec<Guess>,
    current: String,
    status: Status,
}

/// Why a guess could not be submitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmitError {
    /// Fewer than [`WORD_LEN`] letters have been entered.
    Incomplete,
    /// The game is already won or lost.
    GameOver,
}

impl Game {
    /// Create a new game for the given lowercase, five-letter solution.
    ///
    /// # Panics
    /// Panics if `solution` is not exactly [`WORD_LEN`] characters.
    pub fn new(solution: &str) -> Self {
        let chars: Vec<char> = solution.chars().collect();
        assert_eq!(chars.len(), WORD_LEN, "solution must be {WORD_LEN} letters");
        let solution: [char; WORD_LEN] = chars.try_into().expect("length checked above");
        Self {
            solution,
            guesses: Vec::with_capacity(MAX_GUESSES),
            current: String::new(),
            status: Status::Playing,
        }
    }

    pub fn status(&self) -> Status {
        self.status
    }

    pub fn guesses(&self) -> &[Guess] {
        &self.guesses
    }

    /// The letters of the in-progress guess that has not yet been submitted.
    pub fn current_input(&self) -> &str {
        &self.current
    }

    /// The solution, revealed for display once the game is lost.
    pub fn solution(&self) -> String {
        self.solution.iter().collect()
    }

    /// Append a letter to the current guess, if there is room and the game is live.
    pub fn type_letter(&mut self, c: char) {
        if self.status != Status::Playing {
            return;
        }
        if !c.is_ascii_alphabetic() {
            return;
        }
        if self.current.chars().count() < WORD_LEN {
            self.current.push(c.to_ascii_lowercase());
        }
    }

    /// Remove the last letter from the current guess.
    pub fn backspace(&mut self) {
        if self.status != Status::Playing {
            return;
        }
        self.current.pop();
    }

    /// Submit the current guess, scoring it against the solution.
    ///
    /// Returns the scored [`Guess`] on success. Fails if fewer than
    /// [`WORD_LEN`] letters have been entered or the game is over.
    pub fn submit(&mut self) -> Result<&Guess, SubmitError> {
        if self.status != Status::Playing {
            return Err(SubmitError::GameOver);
        }
        if self.current.chars().count() != WORD_LEN {
            return Err(SubmitError::Incomplete);
        }

        let letters: [char; WORD_LEN] = self
            .current
            .chars()
            .collect::<Vec<_>>()
            .try_into()
            .expect("length checked above");
        let feedback = score(&letters, &self.solution);

        let won = feedback.iter().all(|&s| s == LetterState::Correct);
        self.guesses.push(Guess { letters, feedback });
        self.current.clear();

        if won {
            self.status = Status::Won;
        } else if self.guesses.len() >= MAX_GUESSES {
            self.status = Status::Lost;
        }

        Ok(self.guesses.last().expect("just pushed"))
    }

    /// The best-known feedback for every letter that has been guessed, used to
    /// colour the on-screen keyboard. `Correct` outranks `Present` outranks
    /// `Absent`.
    pub fn letter_hints(&self) -> HashMap<char, LetterState> {
        let mut hints: HashMap<char, LetterState> = HashMap::new();
        for guess in &self.guesses {
            for (&c, &state) in guess.letters.iter().zip(guess.feedback.iter()) {
                let entry = hints.entry(c).or_insert(state);
                if rank(state) > rank(*entry) {
                    *entry = state;
                }
            }
        }
        hints
    }
}

/// Priority of a letter state for keyboard colouring.
fn rank(state: LetterState) -> u8 {
    match state {
        LetterState::Correct => 2,
        LetterState::Present => 1,
        LetterState::Absent => 0,
    }
}

/// Score a guess against a solution, correctly handling duplicate letters.
///
/// Greens are assigned first; remaining solution letters are then consumed by
/// yellows left-to-right, so a duplicate letter in the guess is only marked
/// `Present` if there is an unmatched copy left in the solution.
fn score(guess: &[char; WORD_LEN], solution: &[char; WORD_LEN]) -> [LetterState; WORD_LEN] {
    let mut feedback = [LetterState::Absent; WORD_LEN];

    // Count letters in the solution that aren't already an exact match.
    let mut remaining: HashMap<char, usize> = HashMap::new();
    for i in 0..WORD_LEN {
        if guess[i] == solution[i] {
            feedback[i] = LetterState::Correct;
        } else {
            *remaining.entry(solution[i]).or_insert(0) += 1;
        }
    }

    for i in 0..WORD_LEN {
        if feedback[i] == LetterState::Correct {
            continue;
        }
        if let Some(count) = remaining.get_mut(&guess[i])
            && *count > 0
        {
            feedback[i] = LetterState::Present;
            *count -= 1;
        }
    }

    feedback
}

#[cfg(test)]
mod tests {
    use super::LetterState::*;
    use super::*;

    fn score_str(guess: &str, solution: &str) -> Vec<LetterState> {
        let g: [char; WORD_LEN] = guess.chars().collect::<Vec<_>>().try_into().unwrap();
        let s: [char; WORD_LEN] = solution.chars().collect::<Vec<_>>().try_into().unwrap();
        score(&g, &s).to_vec()
    }

    #[test]
    fn all_correct() {
        assert_eq!(score_str("crane", "crane"), vec![Correct; 5]);
    }

    #[test]
    fn all_absent() {
        assert_eq!(score_str("fghij", "crane"), vec![Absent; 5]);
    }

    #[test]
    fn mixed_feedback() {
        // solution "crane", guess "score":
        // s absent, c present, o absent, r present, e correct (matches position 4).
        assert_eq!(
            score_str("score", "crane"),
            vec![Absent, Present, Absent, Present, Correct]
        );
    }

    #[test]
    fn duplicate_in_guess_only_one_in_solution() {
        // solution "abide" has one 'a'; guess "aaaaa" -> first 'a' correct, rest absent.
        assert_eq!(
            score_str("aaaaa", "abide"),
            vec![Correct, Absent, Absent, Absent, Absent]
        );
    }

    #[test]
    fn duplicate_present_not_over_counted() {
        // solution "abbey", guess "babes":
        // b(0) present, a(1) present, b(2) correct, e(3) correct, s(4) absent.
        assert_eq!(
            score_str("babes", "abbey"),
            vec![Present, Present, Correct, Correct, Absent]
        );
    }

    #[test]
    fn green_takes_priority_over_yellow_for_duplicates() {
        // solution "eerie", guess "three": only positions matching count get coloured.
        // r absent, ee -> last 'e' is correct (pos4), other letters scored by count.
        let fb = score_str("three", "eerie");
        assert_eq!(fb[4], Correct); // final e matches
    }

    #[test]
    fn winning_guess_sets_status() {
        let mut game = Game::new("crane");
        for c in "crane".chars() {
            game.type_letter(c);
        }
        assert!(game.submit().is_ok());
        assert_eq!(game.status(), Status::Won);
    }

    #[test]
    fn submit_incomplete_is_rejected() {
        let mut game = Game::new("crane");
        game.type_letter('c');
        game.type_letter('r');
        assert_eq!(game.submit(), Err(SubmitError::Incomplete));
        assert_eq!(game.current_input(), "cr");
    }

    #[test]
    fn cannot_type_more_than_word_len() {
        let mut game = Game::new("crane");
        for c in "abcdefg".chars() {
            game.type_letter(c);
        }
        assert_eq!(game.current_input().chars().count(), WORD_LEN);
    }

    #[test]
    fn losing_after_six_wrong_guesses() {
        let mut game = Game::new("crane");
        for _ in 0..MAX_GUESSES {
            for c in "fghij".chars() {
                game.type_letter(c);
            }
            game.submit().unwrap();
        }
        assert_eq!(game.status(), Status::Lost);
        assert_eq!(game.submit(), Err(SubmitError::GameOver));
    }

    #[test]
    fn keyboard_hints_track_best_state() {
        let mut game = Game::new("crane");
        for c in "score".chars() {
            game.type_letter(c);
        }
        game.submit().unwrap();
        let hints = game.letter_hints();
        assert_eq!(hints[&'e'], Correct);
        assert_eq!(hints[&'c'], Present);
        assert_eq!(hints[&'s'], Absent);
    }
}
