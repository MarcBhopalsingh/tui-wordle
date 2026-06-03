Basic idea:
TUI app to play the NYT Daily Wordle

Functional requirements:
- Open app and fetch puzzle using:
https://www.nytimes.com/svc/wordle/v2/yyyy-mm-dd.json
- Type letters and press enter to submit guess
- Colored feedback based on guess
- Backspace to clear last letter
- Submit guess fails when there are less than 5 letters entered

Non functional:
- Modern TUI experience with pleasant UI/UX

Out of scope for now:
- checking if a word is a valid word
- caching the daily word
- past words