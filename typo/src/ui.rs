use crate::{config::Config, state::State};
use color_eyre::Result;

pub fn run_ui(_state: State, _config: &Config) -> Result<bool> {
    Ok(false)
}
