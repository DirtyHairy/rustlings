use std::path::Path;

use anyhow::Result;
use rustlings::{audio::SoundImageAdlib, game_data::read_game_data};

pub fn main(path: &Path) -> Result<()> {
    let game_data = read_game_data(path)?;
    let mut sound_image = SoundImageAdlib::new(&game_data.sound_image_adlib, 44100)?;

    sound_image.init()?;
    sound_image.set_tune(0x03)?;

    for _ in 0..700 {
        sound_image.tick()?;
    }

    Ok(())
}
