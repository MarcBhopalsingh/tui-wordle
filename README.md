# tui-wordle

A terminal UI for playing the [NYT Daily Wordle], built with [Ratatui].

It fetches the current day's puzzle from the NYT service, then lets you play it
in your terminal with the familiar colored feedback and an on-screen keyboard
that tracks which letters you've ruled in or out.

## Playing

```sh
cargo run --release
```

- **Type** letters to fill in a guess.
- **Enter** submits the guess (only when all five letters are entered).
- **Backspace** deletes the last letter.
- **Esc** (or **q** once the game is over) quits.

Feedback follows the usual Wordle rules:

- 🟩 green — right letter, right spot
- 🟨 yellow — right letter, wrong spot
- ⬛ gray — not in the word

## How it works

| Module       | Responsibility                                                    |
| ------------ | ----------------------------------------------------------------- |
| `puzzle.rs`  | Fetches today's puzzle from the NYT service.                      |
| `game.rs`    | Pure game logic and feedback scoring (duplicate-aware), unit-tested. |
| `app.rs`     | Application state and key handling, independent of rendering.     |
| `ui.rs`      | Ratatui rendering of the board, keyboard, and status.             |
| `main.rs`    | Terminal setup and the event loop; fetches on a background thread.|

The puzzle is downloaded on a background thread so the loading screen stays
responsive. Networking uses [`ureq`] with rustls, so no OpenSSL is required.

[Ratatui]: https://ratatui.rs
[NYT Daily Wordle]: https://www.nytimes.com/games/wordle
[`ureq`]: https://docs.rs/ureq

## License

Copyright (c) Marc Bhopalsingh <marcbhopalsingh@gmail.com>

This project is licensed under the MIT license ([LICENSE] or <http://opensource.org/licenses/MIT>)

[LICENSE]: ./LICENSE
