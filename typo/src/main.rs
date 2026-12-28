use crate::{config::Config, state::State, text::get_text, ui::run_ui};
use color_eyre::eyre::Result;
mod app;
mod config;
mod state;
mod text;
mod ui;
fn main() -> Result<()> {
    //Install for better error messages
    color_eyre::install()?;
    //Config will have the basic elements of each typing session
    let config = Config::new();

    loop {
        //get text
        let text = get_text(&config)?;
        let state = State::new(text);

        let should_loop = run_ui(state, &config)?;
        if !should_loop {
            break;
        }
    }
    Ok(())
}
