use std::{io::stdout, time::Duration};

use crate::{
    config::Config,
    state::{self, State},
};
use color_eyre::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture},
    execute,
};
//In charge of ui and running tests
pub fn run_ui(state: State, config: &Config) -> Result<bool> {
    //create terminal
    let terminal = ratatui::init();
    //Get movements
    execute!(stdout(), EnableMouseCapture)?;

    let app = App::new(state, config);

    //Every frame it will draw the elements
    loop {
        terminal.draw(|frame| app.draw(frame))?;

        //Check if it should leave
        if app.should_quit {
            break;
        }

        //Check key presses every 100 ms
        if event::pull(Duration::from_millis(100))? {
            if let event::Key(key_code) = event::reasd()? {
                app.handle_key_press(key_code.code, key_code.modifiers);
            }
        }
    }
    ratatui::restore();
    //Stop mouse capture
    execute!(stdout(), DisableMouseCapture);
    Ok(false)
}
