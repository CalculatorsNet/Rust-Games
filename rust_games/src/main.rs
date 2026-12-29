use color_eyre::eyre::Result;
use rand::RngExt;
use std::io;
fn main() -> Result<()> {
    //Initialization
    color_eyre::install()?;
    //Games calls (number guess for now)
    number_guess();
    Ok(())
}

fn number_guess() {
    //Creates a random number every time
    let mut random = rand::rng();
    //Positive number
    let target: u32 = random.random_range(1..=10);
    println!("Number Guess!");
    loop {
        println!("Pick a number from 1 to 10");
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
            println!("Higher");
        } else if target < converted_guess {
            println!("Lower");
        }
    }
}

fn
