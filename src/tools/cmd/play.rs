use std::path::Path;

use anyhow::Result;
use rustlings::{audio::no86::Emulator, game_data::read_game_data};

pub fn main(path: &Path) -> Result<()> {
    let game_data = read_game_data(path)?;

    let mut emulator = Emulator::new(&game_data.audio_driver)?;

    emulator.run(0x01, 0x01)?;
    emulator.run(0x02, 0x00)?;
    emulator.run(0x03, 0x42)?;
    emulator.run(0x04, 0x30)?;
    emulator.run(0x05, 0x22)?;

    Ok(())
}
