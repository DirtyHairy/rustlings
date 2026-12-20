use std::{
    io::{Write, stdout},
    path::Path,
};

use anyhow::Result;
use rustlings::{audio::SoundImageAdlib, game_data::read_game_data};

const SAMPLE_RATE: u32 = 44100;

pub fn main(game_path: &Path, target_file: &Path, tune: u8, fx: u8, seconds: u32) -> Result<()> {
    let game_data = read_game_data(game_path)?;
    let mut sound_image = SoundImageAdlib::new(&game_data.sound_image_adlib, SAMPLE_RATE)?;

    sound_image.init()?;
    sound_image.set_tune(tune)?;
    sound_image.set_fx(fx)?;

    let mut buffer: Vec<i16> = vec![0; 2 * SAMPLE_RATE as usize];

    let spec = hound::WavSpec {
        bits_per_sample: 16,
        channels: 2,
        sample_format: hound::SampleFormat::Int,
        sample_rate: 44100,
    };

    let mut writer = hound::WavWriter::create(target_file, spec)?;

    print!("rendering");
    stdout().flush()?;

    for _ in 1..=seconds {
        sound_image.generate_samples(&mut buffer)?;
        buffer
            .iter()
            .try_for_each(|sample| writer.write_sample(*sample))?;

        print!(".");
        stdout().flush()?;
    }

    println!();
    writer.finalize()?;

    Ok(())
}
