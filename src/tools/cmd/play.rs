use std::path::Path;

use anyhow::Result;
use rustlings::{audio::AudioDriver, game_data::read_game_data};

pub fn main(path: &Path) -> Result<()> {
    let game_data = read_game_data(path)?;
    let mut audio_driver = AudioDriver::new(&game_data.audio_driver, 44100)?;

    audio_driver.init()?;
    audio_driver.set_tune(0x03)?;

    for _ in 0..700 {
        audio_driver.tick()?;
    }

    Ok(())
}
