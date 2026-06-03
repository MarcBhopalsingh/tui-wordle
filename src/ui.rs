//! Terminal rendering for the Wordle app.

use ratatui::Frame;
use ratatui::layout::{Constraint, Flex, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Paragraph};

use crate::app::{App, Stage};
use crate::game::{Game, Guess, LetterState, MAX_GUESSES, Status, WORD_LEN};

// The classic Wordle palette.
const CORRECT: Color = Color::Rgb(83, 141, 78);
const PRESENT: Color = Color::Rgb(181, 159, 59);
const ABSENT: Color = Color::Rgb(58, 58, 60);
const EMPTY: Color = Color::Rgb(30, 30, 32);
const PENDING: Color = Color::Rgb(45, 45, 48);
const KEY_IDLE: Color = Color::Rgb(75, 75, 80);
const INK: Color = Color::Rgb(248, 248, 248);
const DIM: Color = Color::Rgb(130, 130, 138);

// Tile geometry, in terminal cells.
const TILE_W: u16 = 6;
const TILE_H: u16 = 3;
const GAP: u16 = 1;

/// Entry point: render the whole UI for the current app state.
pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    frame.render_widget(
        Block::new().style(Style::new().bg(Color::Rgb(18, 18, 19))),
        area,
    );

    match &app.stage {
        Stage::Loading => {
            render_centered_message(frame, area, "WORDLE", "Fetching today's puzzle…", DIM)
        }
        Stage::Error(reason) => render_centered_message(
            frame,
            area,
            "Couldn't load the puzzle",
            &format!("{reason}\n\nPress any key to exit."),
            Color::Rgb(214, 92, 92),
        ),
        Stage::Ready { game, id, date } => render_game(frame, area, app, game, *id, date),
    }
}

/// Lay out and draw the playable game screen.
fn render_game(frame: &mut Frame, area: Rect, app: &App, game: &Game, id: u32, date: &str) {
    let board_h = MAX_GUESSES as u16 * TILE_H + (MAX_GUESSES as u16 - 1) * GAP;
    let board_w = WORD_LEN as u16 * TILE_W + (WORD_LEN as u16 - 1) * GAP;

    // A vertically centered column holding every element.
    let [column] = Layout::vertical([Constraint::Length(board_h + 11)])
        .flex(Flex::Center)
        .areas(area);

    let [header, _g1, board, status, _g2, keyboard, footer] = Layout::vertical([
        Constraint::Length(1),       // header
        Constraint::Length(1),       // gap
        Constraint::Length(board_h), // board
        Constraint::Length(1),       // status
        Constraint::Length(1),       // gap
        Constraint::Length(3),       // keyboard
        Constraint::Length(1),       // footer
    ])
    .areas(column);

    render_header(frame, header, id, date);
    render_board(frame, board, board_w, game);
    render_status(frame, status, app, game);
    render_keyboard(frame, keyboard, game);
    render_footer(frame, footer, game);
}

fn render_header(frame: &mut Frame, area: Rect, id: u32, date: &str) {
    let title = Line::from(vec![
        Span::styled("WORDLE", Style::new().fg(INK).add_modifier(Modifier::BOLD)),
        Span::styled(format!("  #{id} · {date}"), Style::new().fg(DIM)),
    ]);
    frame.render_widget(Paragraph::new(title).centered(), area);
}

fn render_board(frame: &mut Frame, area: Rect, board_w: u16, game: &Game) {
    let [board] = Layout::horizontal([Constraint::Length(board_w)])
        .flex(Flex::Center)
        .areas(area);

    let rows: [Rect; MAX_GUESSES] = Layout::vertical([Constraint::Length(TILE_H); MAX_GUESSES])
        .spacing(GAP)
        .areas(board);

    let submitted = game.guesses();
    let current = game.current_input();

    for (r, row) in rows.into_iter().enumerate() {
        let cells: [Rect; WORD_LEN] = Layout::horizontal([Constraint::Length(TILE_W); WORD_LEN])
            .spacing(GAP)
            .areas(row);

        if let Some(guess) = submitted.get(r) {
            render_submitted_row(frame, &cells, guess);
        } else if r == submitted.len() {
            render_current_row(frame, &cells, current);
        } else {
            render_empty_row(frame, &cells);
        }
    }
}

fn render_submitted_row(frame: &mut Frame, cells: &[Rect; WORD_LEN], guess: &Guess) {
    for ((&cell, &letter), &state) in cells.iter().zip(&guess.letters).zip(&guess.feedback) {
        let bg = match state {
            LetterState::Correct => CORRECT,
            LetterState::Present => PRESENT,
            LetterState::Absent => ABSENT,
        };
        render_tile(frame, cell, Some(letter), bg, INK);
    }
}

fn render_current_row(frame: &mut Frame, cells: &[Rect; WORD_LEN], input: &str) {
    let typed: Vec<char> = input.chars().collect();
    for (i, &cell) in cells.iter().enumerate() {
        match typed.get(i) {
            Some(&c) => render_tile(frame, cell, Some(c), PENDING, INK),
            None => render_tile(frame, cell, None, EMPTY, INK),
        }
    }
}

fn render_empty_row(frame: &mut Frame, cells: &[Rect; WORD_LEN]) {
    for &cell in cells {
        render_tile(frame, cell, None, EMPTY, INK);
    }
}

/// Draw a single tile: a filled rectangle with a centred, uppercase letter.
fn render_tile(frame: &mut Frame, area: Rect, letter: Option<char>, bg: Color, fg: Color) {
    let glyph = letter
        .map(|c| c.to_ascii_uppercase().to_string())
        .unwrap_or_default();
    // A blank leading line vertically centres the glyph within the 3-row tile.
    let text = Text::from(vec![
        Line::default(),
        Line::from(Span::styled(
            glyph,
            Style::new().fg(fg).add_modifier(Modifier::BOLD),
        ))
        .centered(),
    ]);
    frame.render_widget(
        Paragraph::new(text).block(Block::new().style(Style::new().bg(bg))),
        area,
    );
}

fn render_status(frame: &mut Frame, area: Rect, app: &App, game: &Game) {
    let line = match game.status() {
        Status::Won => {
            let attempts = game.guesses().len();
            Line::from(Span::styled(
                format!("Solved in {attempts}/{MAX_GUESSES}! 🎉"),
                Style::new().fg(CORRECT).add_modifier(Modifier::BOLD),
            ))
        }
        Status::Lost => Line::from(Span::styled(
            format!("The word was {}", game.solution().to_uppercase()),
            Style::new()
                .fg(Color::Rgb(214, 92, 92))
                .add_modifier(Modifier::BOLD),
        )),
        Status::Playing => match &app.flash {
            Some(msg) => Line::from(Span::styled(
                msg.clone(),
                Style::new().fg(PRESENT).add_modifier(Modifier::BOLD),
            )),
            None => Line::default(),
        },
    };
    frame.render_widget(Paragraph::new(line).centered(), area);
}

fn render_keyboard(frame: &mut Frame, area: Rect, game: &Game) {
    const ROWS: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];
    let hints = game.letter_hints();

    let lines: Vec<Line> = ROWS
        .iter()
        .map(|row| {
            let mut spans: Vec<Span> = Vec::new();
            for c in row.chars() {
                let bg = match hints.get(&c) {
                    Some(LetterState::Correct) => CORRECT,
                    Some(LetterState::Present) => PRESENT,
                    Some(LetterState::Absent) => ABSENT,
                    None => KEY_IDLE,
                };
                spans.push(Span::styled(
                    format!(" {} ", c.to_ascii_uppercase()),
                    Style::new().bg(bg).fg(INK).add_modifier(Modifier::BOLD),
                ));
                spans.push(Span::raw(" "));
            }
            spans.pop(); // trailing separator
            Line::from(spans).centered()
        })
        .collect();

    frame.render_widget(Paragraph::new(lines), area);
}

fn render_footer(frame: &mut Frame, area: Rect, game: &Game) {
    let text = if game.status() == Status::Playing {
        "Enter submit · Backspace delete · Esc quit"
    } else {
        "Press q or Esc to quit"
    };
    frame.render_widget(
        Paragraph::new(Span::styled(text, Style::new().fg(DIM))).centered(),
        area,
    );
}

/// Render a simple two-line centred message (loading / error screens).
fn render_centered_message(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    body: &str,
    body_color: Color,
) {
    let mut lines = vec![
        Line::from(Span::styled(
            title,
            Style::new().fg(INK).add_modifier(Modifier::BOLD),
        ))
        .centered(),
        Line::default(),
    ];
    for body_line in body.lines() {
        lines.push(Line::from(Span::styled(body_line, Style::new().fg(body_color))).centered());
    }

    let [centered] = Layout::vertical([Constraint::Length(lines.len() as u16)])
        .flex(Flex::Center)
        .areas(area);
    frame.render_widget(Paragraph::new(lines).centered(), centered);
}
