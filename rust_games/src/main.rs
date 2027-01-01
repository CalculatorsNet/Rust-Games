// use color_eyre::eyre::Result;
// use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use rand::RngExt;
// use ratatui::{
//     layout::{Constraint, Direction, Layout},
//     widgets::{Block, Borders, Paragraph},
// };
use std::io;

fn main() {
    //Initialization
    // color_eyre::install()?;
    game_menu();
}
fn game_menu() {
    println!("");
    loop {
        //prompt user for game
        println!(
            "Games:\n(q for quit)\n\n1) Guess the Number\n2) Rock, Paper, Scissor\n3) Hangman\n4) Tic Tac Toe"
        );
        let mut response: String = String::new();
        io::stdin().read_line(&mut response).unwrap();
        let converted_reponse = response.trim();
        if converted_reponse == "1" {
            //Clears console
            print!("\x1B[2J\x1B[1;1H");
            number_guess();
            break;
        } else if converted_reponse == "2" {
            print!("\x1B[2J\x1B[1;1H");
            rock_paper_scissors();
            break;
        } else if converted_reponse == "3" {
            print!("\x1B[2J\x1B[1;1H");
            hangman();
            break;
        } else if converted_reponse == "4" {
            print!("\x1B[2J\x1B[1;1H");
            tic_tac_toe();
            break;
        } else if converted_reponse == "q" {
            std::process::exit(0);
        } else {
            println!("Please enter a valid option (Ex. 1)");
        }
    }
}

fn number_guess() {
    //line break
    println!("");
    //Creates a random number every time
    let mut random = rand::rng();
    //Positive number 1-100
    let target: u32 = random.random_range(1..=100);
    println!("Number Guess!");
    loop {
        println!("Pick a number from 1 to 100");
        let mut guess = String::new();
        //reads the actual stirng that was written and assigns it to guess
        io::stdin().read_line(&mut guess).unwrap();
        //removes the enter
        let converted_guess: u32 = guess.trim().parse().unwrap();
        //check
        if target == converted_guess {
            println!("Great job you got it!");
            break;
        } else if target > converted_guess {
            println!("Hint: Higher");
        } else if target < converted_guess {
            println!("Hint: Lower");
        }
        //line break
        println!("\n");
    }
    game_menu();
}

//Note to self: Use match and enum later
fn rock_paper_scissors() {
    //line break
    println!("");
    println!("Rock Paper Scissors");
    // choose a random action
    let actions = vec!["rock", "paper", "scissor"];
    //only break loop if you win
    loop {
        //Initialize random number generator
        let mut random = rand::rng();
        //Choose a random action
        let random_action = actions[random.random_range(0..=2)];
        //prompt user for action
        println!("rock...paper...scissor...SHOOT!");
        let mut user_action: String = String::new();
        io::stdin().read_line(&mut user_action).unwrap();
        let converted_user_action = user_action.trim();

        //Rules
        //ROCK section:  rock > scissors; rock < paper; rock = rock
        // PAPER section: paper > rock; paper < scissor; paper = paper
        // SCISSOR section: scissor > paper; scissor < rock; scissor = scissor
        if converted_user_action == random_action {
            rps_scoreboard(converted_user_action, random_action, "Tie");
        } else if converted_user_action == "rock" {
            if random_action == "scissor" {
                rps_scoreboard(converted_user_action, random_action, "You Win!");
                break;
            } else if random_action == "paper" {
                rps_scoreboard(
                    converted_user_action,
                    random_action,
                    "You Lose :( Try again",
                );
            }
        } else if converted_user_action == "paper" {
            if random_action == "scissor" {
                rps_scoreboard(
                    converted_user_action,
                    random_action,
                    "You Lose :( Try again",
                );
            } else if random_action == "rock" {
                rps_scoreboard(converted_user_action, random_action, "You Win!");
                break;
            }
        } else if converted_user_action == "scissor" {
            if random_action == "paper" {
                rps_scoreboard(converted_user_action, random_action, "You Win!");
                break;
            } else if random_action == "rock" {
                rps_scoreboard(
                    converted_user_action,
                    random_action,
                    "You Lose :( Try again",
                );
            }
        } else {
            println!("Please Enter a valid move");
        }
    }
    game_menu();
}

// takes in the user and bot actions + outocme and cleanlyu formats them as print statement
fn rps_scoreboard(user_score: &str, bot_score: &str, outcome: &str) {
    //Built in function to handle spacing; calculated with inner width - prefix length
    println!("`  `   `   `   `   `   `   `   `   `");
    println!("`  You: {}", user_score);
    println!("`  Bot: {}", bot_score);
    println!("`  Outcome: {}", outcome);
    println!("`  `   `   `   `   `   `   `   `   `");
    //line break to stop clutter
    println!("\n");
}

//Hangman
fn hangman() {
    //line break
    println!("");
    //Create an array of random words
    let words = vec![
        "tigers are super cool",
        "leopards are also cool",
        "panthers can be black",
        "lions like to lay down",
        "puma is a sports brand",
        "cheetahs are very fast",
    ];
    //Initialize random number generator
    let mut random = rand::rng();
    // Choose random word
    let hang_word = words[random.random_range(0..=words.len() - 1)];
    //convert hang word into a vector of strings
    let word_chars: Vec<char> = hang_word.chars().collect();
    //convert the string to the correct length of underscores, store it as an array and print the contents of array
    let converted = hangman_convert(hang_word);
    println!("Real word: {}", hang_word);
    println!(
        "Hangman format: {}",
        //Loops through all, converts into string, turns them into vectors then a string
        converted
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    let mut full_guess: Vec<char> = converted.clone();
    let mut done: bool;
    let mut wrong = 0;
    //stores all of the guessed letters
    let mut incorrect_letters_guessed: Vec<char> = Vec::new();
    loop {
        println!("Make a letter guess (hint: wild cats)");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        //remove space and get first character
        let char_guess: Option<char> = input.trim().chars().next();
        //store fully guessed word (initially all spaces) as a vector
        //Convert char_guess to a normal char and update value of full_guess with new characters from guess
        let guess: char = char_guess.unwrap_or(' ');
        let (found, mut full_guess) = hangman_search(&word_chars, &mut full_guess, guess);
        let was_found: bool = found;
        //check if the wrong character is already inside of the incorrect gues slsit
        for i in 0..incorrect_letters_guessed.len() {
            if incorrect_letters_guessed[i] == guess {
                //will already increase by 1 later so subtract one to make net difference of wrong = 0 (no penalty for guessing same wrong multiple times)
                wrong -= 1;
            }
        }
        let total_chances = 5;
        if !was_found {
            //increase wrong guesses to remove life
            wrong += 1;
        }
        done = hang_over(&word_chars, &mut full_guess);
        //only add to letters guessed if letter guessed is new and not part of the word
        if !hang_check_letters_guessed(&incorrect_letters_guessed, guess) && !was_found {
            //add guess character to list if not already there
            incorrect_letters_guessed.push(guess);
        }
        //Creates scoreboard
        hang_scoreboard(
            wrong,
            total_chances,
            &full_guess,
            &incorrect_letters_guessed,
        );
        if done {
            break;
        } else if wrong > total_chances {
            println!("You Lost! Guess better next time");
            println!("THE PHRASE WAS {}", hang_word);
            break;
        }
    }
    game_menu();
}

//only does single words right now so no need to worry about spaces
fn hangman_convert(word: &str) -> Vec<char> {
    //declare vector of characters
    let mut hang_chars: Vec<char> = Vec::new();
    //create underscore for every letter of word
    for i in 0..word.chars().count() {
        let ch = word.chars().nth(i).unwrap();
        if ch != ' ' {
            hang_chars.push('_');
        } else {
            hang_chars.push(' ');
        }
    }
    hang_chars
}

//Searches the word for the guess word and checks if the current guess has the characters
fn hangman_search(word_chars: &[char], full_guess: &mut [char], guess: char) -> (bool, Vec<char>) {
    let mut found: bool = false;
    let mut index = vec![];
    //for loop must incriment by 2 for the full guess because it includes spaces
    // for loop searches through word to see if it has the character guess
    for i in 0..word_chars.len() {
        if word_chars[i] == guess {
            found = true;
            //add the index of where the character was found
            index.push(i);
        }
    }

    if found {
        //set all of the values in the full_guess array to have the value of the guessed character at the index it was found at
        for j in 0..index.len() {
            full_guess[index[j]] = guess;
        }
    }
    (found, full_guess.to_vec())
}

fn hang_over(word_chars: &[char], full_guess: &mut [char]) -> bool {
    let mut done = true;
    //check if all values are the same
    for i in 0..word_chars.len() {
        if word_chars[i] != full_guess[i] {
            done = false;
        }
    }
    done
}

//Checks which letters have been checked and returns bool if the current letter has already been guessed
// If it has not then it will return true and will be added to incorrect_letters_guessed vector
fn hang_check_letters_guessed(incorrect_letters_guessed: &[char], guess: char) -> bool {
    let mut already_there = false;
    for i in 0..incorrect_letters_guessed.len() {
        if incorrect_letters_guessed[i] == guess {
            already_there = true;
        }
    }
    already_there
}
//Must output lives and reduce the lives if wrong_guesses increases
fn hang_scoreboard(
    wrong: i32,
    total_chances: i32,
    full_guess: &[char],
    incorrect_letters_guessed: &[char],
) {
    //print what has been guessed
    println!(
        "Guess so far: {}",
        full_guess
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    println!(
        "Letters guessed {}",
        incorrect_letters_guessed
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<_>>()
            .join(" ")
    );
    //lives left
    print!("Lives left ");
    for _i in 0..(total_chances - wrong) {
        print!(" * ");
    }
    //Line break
    println!("\n");
}

fn tic_tac_toe() {
    //line break
    println!("");
    const X_SIZE: usize = 3;
    const Y_SIZE: usize = 3;
    //Create a fixed-size 2d vector with x and y
    let mut board: [[&str; X_SIZE]; Y_SIZE] = [["-", "-", "-"], ["-", "-", "-"], ["-", "-", "-"]];
    //TESTING: Show board
    tic_show_board(&board);
    let mut game_over: bool = false;
    let mut user_win: bool = false;
    let mut bot_win: bool = false;
    while !game_over {
        //Prompt user for move
        println!("Make a move (top left corner = 1,1)");
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let chosen_move = input.trim();
        let [row, col] = convert_to_tic(&chosen_move);
        if board[row][col] != "-" {
            tic_show_board(&board);
            println!("THAT SPOT IS NOT EMPTY.");
        } else {
            board[row][col] = "X";
            //check if game over already after user move
            // bot no longer needs to move
            game_over = tic_check_board(&board);
            user_win = tic_check_winner(&board, "X");
            if game_over {
                break;
            }
            //returns the values
            let bot_move: [usize; 2] = bot_move_tic(&board);
            board[bot_move[0]][bot_move[1]] = "O";
            tic_show_board(&board);
            game_over = tic_check_board(&board);
            user_win = tic_check_winner(&board, "X");
            bot_win = tic_check_winner(&board, "O");

            if user_win || bot_win {
                break;
            }
        }
    }

    //Order matters because tie will always show up when the game is over if it is first
    if user_win {
        println!("`  `   `   `   `   `   `   `   `   `");
        println!("Game Over: YOU WON!");
        println!("`  `   `   `   `   `   `   `   `   `");
    } else if bot_win {
        println!("`  `   `   `   `   `   `   `   `   `");
        println!("Game Over: BOT WON");
        println!("`  `   `   `   `   `   `   `   `   `");
    } else if game_over {
        println!("`  `   `   `   `   `   `   `   `   `");
        println!("Game Over: TIE");
        println!("`  `   `   `   `   `   `   `   `   `");
    }

    //show the last move before win, lose, or tie
    tic_show_board(&board);
    game_menu();
}

//Takes in board 2d vector and outputs the contents
fn tic_show_board<const X_SIZE: usize, const Y_SIZE: usize>(board: &[[&str; X_SIZE]; Y_SIZE]) {
    for i in 0..X_SIZE {
        for j in 0..Y_SIZE {
            print!(" {} ", board[i][j]);
        }
        println!("");
    }
}

//Converts user input into a vector of size 2
fn convert_to_tic(raw: &str) -> [usize; 2] {
    //user input has a comma to separate so use that to separate the x and y
    let parts: Vec<&str> = raw.split(',').collect();
    let r = parts[0].trim().parse::<usize>().unwrap();
    let c = parts[1].trim().parse::<usize>().unwrap();
    //arrays start at 0 but told user to start at 1 so must adjust
    [r - 1, c - 1]
}

//ISSUE: loops indefintely if there is no spot ont eh board that is empty
//Bot choses a random move from the grid that is not taken already
fn bot_move_tic<const X_SIZE: usize, const Y_SIZE: usize>(
    board: &[[&str; X_SIZE]; Y_SIZE],
) -> [usize; 2] {
    let mut random = rand::rng();
    // let mut found_empty = false;
    let mut coords: [usize; 2] = [0, 0];
    let mut valid_move_found = false;

    //check if there are even any valid moves left
    if !tic_check_board(board) {
        //Choose a random x and y until it finds one that is not an X or O
        while !valid_move_found {
            let x = random.random_range(0..=X_SIZE - 1);
            let y = random.random_range(0..=Y_SIZE - 1);

            //if valid move is found then add it
            if board[x][y] == "-" {
                // found_empty = true;
                coords = [x, y];
                valid_move_found = true;
            }
        }
    }

    coords
}
//Checks if there are any remaining moves
fn tic_check_board<const X_SIZE: usize, const Y_SIZE: usize>(
    board: &[[&str; X_SIZE]; Y_SIZE],
) -> bool {
    let mut no_more_moves = true;
    for i in 0..X_SIZE {
        for j in 0..Y_SIZE {
            if board[i][j] == "-" {
                no_more_moves = false;
            }
        }
    }
    no_more_moves
}

//Checks who won based on the balue to search for
fn tic_check_winner<const X_SIZE: usize, const Y_SIZE: usize>(
    board: &[[&str; X_SIZE]; Y_SIZE],
    value: &str,
) -> bool {
    let value_to_search = value;
    //Count occurance of value
    let mut row_count = 0;
    let mut column_count = 0;
    let mut left_right_diag_count = 0;
    let mut right_left_diag_count = 0;
    let mut win = false;
    for x in 0..X_SIZE {
        for y in 0..Y_SIZE {
            //searches row
            if board[x][y] == value_to_search {
                row_count += 1;
            }
            //searches column
            if board[y][x] == value_to_search {
                column_count += 1;
            }
            //diagonal from left to right
            // Must add y to x so that it moves down by step
            // must check if x + y is less than the max x because then it will be index out of bounds
            if x + y < X_SIZE && x == 0 {
                if board[0 + y][y] == value_to_search {
                    left_right_diag_count += 1;
                }
            }
            //diagonal right to left
            // Must do check to see if  x and y are gratear than max
            if x + y < X_SIZE {
                if board[0 + y][Y_SIZE - 1 - y] == value_to_search {
                    right_left_diag_count += 1;
                }
            }
        }
        //NOTE: the board will always be a square so the equal part of expression does not matter

        //Identified a full row
        if row_count == X_SIZE {
            win = true;
            break;
        }
        //found full column
        if column_count == Y_SIZE {
            win = true;
            break;
        }
        //found full left to right
        if left_right_diag_count == X_SIZE {
            win = true;
            break;
        }

        if right_left_diag_count == X_SIZE {
            win = true;
            break;
        }
        //reset values
        row_count = 0;
        column_count = 0;
        right_left_diag_count = 0;
        left_right_diag_count = 0;
    }

    win
}
