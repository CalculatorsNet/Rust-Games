use color_eyre::eyre::Result;
// use rand::RngExt;
use std::io;
fn main() -> Result<()> {
    //Initialization
    color_eyre::install()?;
    //Games calls (number guess for now)
    number_guess();
    Ok(())
}

fn number_guess() {
    //In case I want to reuse random number generator
    // let mut random = rand::rng();
    //Positive number
    let target: u32 = rand::random_range(1..=10);
    let converted_target: String = target.to_string();
    println!("Number Guess!");
    loop {
        println!("Pick a number from 1 to 10");
        let mut guess = String::new();
        //reads the actual stirng that was written and assigns it to guess
        io::stdin().read_line(&mut guess).unwrap();
        //removes the enter
        let guess = guess.trim();
        //check
        if converted_target == guess {
            println!("Great job you got it!");
            break;
        } else {
            println!("Try again.");
        }
    }
}
