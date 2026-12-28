use std::io::stdout;

use crate::{
    config::Config,
    state::{self, State},
};
use color_eyre::Result;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
};
//In charge of ui and running tests
pub fn run_ui(state: State, config: &Config) -> Result<bool> {
    //create terminal
    let terminal = ratatui::init();
    //Get movements
    execute!(stdout(), EnableMouseCapture)?;

    let app = App::new(state, config);
    ratatui::restore();
    //Stop mouse capture
    execute!(stdout(), DisableMouseCapture);
    Ok(false)
}
