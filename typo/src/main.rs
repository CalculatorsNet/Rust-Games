use color_eyre::eyre::Result;
use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;

fn main() -> Result<()> {
    //Config will have the basic elements of each typing session
    let conifg = Config::new();
    //Install for better error messages
    color_eyre::install()?;

    let terminal = ratatui::init();
    let result = run(terminal);
    ratatui::restore();
    result
}
fn run(mut terminal: DefaultTerminal) -> Result<()> {
    loop {
        //Handles key presses
        if let Event::Key(key) = event::read()? {
            match key.code {
                event::KeyCode::Esc => return Ok(()),
                _ => {}
            }
        }
    }
}
