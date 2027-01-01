# Rust Games
 ![landing image](https://github.com/CalculatorsNet/Rust-Games/blob/main/images/landing.png)
## Overview
Want a break after a long coding session? This repo has a couple games that can be played in your terminal!
## Games
### Guess the Number
![guess the number image](https://github.com/CalculatorsNet/Rust-Games/blob/main/images/number_guess.png)
- You must guess a number between 1 and 100
- Hints are given to know if the number is higher or lower than your guess
### Rock, Paper, Scissors
![rock paper scissors image](https://github.com/CalculatorsNet/Rust-Games/blob/main/images/rock_paper_scissor.png)
- Input rock,paper, or scissor and the bot will choose a random move
### Tic-Tac-Toe
![tic tac toe image](https://github.com/CalculatorsNet/Rust-Games/blob/main/images/tic_tac_toe.png)
- 3x3 grid where you compete against a **really** bad bot
- Index starts at 1 not 0 (just to troll devs 🙃)
- **IMPORTANT**: Coordinates must be separated by a comma
### Hangman
![hangman image](https://github.com/CalculatorsNet/Rust-Games/blob/main/images/hangman.png)
- A random phrase is chosen and your job is to guess what it is
- Currently only 1 theme (wild cats)
- You have 5 lives; for safety reasons, no man will be hanged if you don't guess the phrase correctly

## Struggles 
This was my first ever Rust project so some of the games ~~might seem~~ are basic. I had another project in mind that was more complex, but I realized imediately that I was getting ahead of myself.

The biggest challenge for me were the data types in Rust and having to declare mutability for every variable. I really liked the error messages though since they were pretty descriptive.

In the end, my favorite game is hangman because all of the time that I spent actually paid off.
## Installation
1. Go to releases on the right panel
2. Under Assets download  **"linux_rust_games"** if you are using Linux or **"windows_rust_games.exe"** if you are on Windows
## Run it
### Linux
```bash
cd ~/Downloads/
chmod +x linux_rust_games
./linux_rust_games
```
### Windows
```markdown
1. Open file explorer
2. Go to Downloads
3. Double click 
```
**Disclaimer**: The file is currently unsigned and gets flagged by Windows Defender, but an appeal has been requested.

## License
See license attached [here](https://github.com/CalculatorsNet/Rust-Games/blob/main/LICENSE)
