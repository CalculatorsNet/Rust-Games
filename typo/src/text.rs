use crate::config::Config;
use color_eyre::eyre::Result;
//random placeholder text for now; apparently constants require uppercase
const TEXT: &'static str = "cool guy this is the best try typing the
world is cool and I like to tyhpe perspective
world is far the best too much car stuff thngs what";
pub fn get_text(_config: &Config) -> Result<String> {
    Ok(TEXT.to_string())
}
