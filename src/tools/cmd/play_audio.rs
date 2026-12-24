use std::path::Path;

use anyhow::Result;
use rustlings::{audio::SoundImageAdlib, game_data::read_game_data};
use sdl3::audio::{AudioCallback, AudioFormat, AudioSpec};

const SAMPLE_RATE: u32 = 44100;

struct SoundImageAudio {
    sound_image: SoundImageAdlib,
    samples: Vec<i16>,
}

impl SoundImageAudio {
    fn new(sound_image: SoundImageAdlib) -> Self {
        Self {
            sound_image,
            samples: Vec::new(),
        }
    }
}

impl AudioCallback<i16> for SoundImageAudio {
    fn callback(&mut self, stream: &mut sdl3::audio::AudioStream, requested: i32) {
        let requested = requested.max(0) as usize;

        if self.samples.len() < requested {
            self.samples.resize(requested, 0);
        }

        if let Err(err) = self
            .sound_image
            .generate_samples(&mut self.samples[0..requested])
        {
            println!("failed to render audio: {}", err);
        }

        if let Err(err) = stream.put_data_i16(&self.samples[0..requested]) {
            println!("failed to enqueue samples: {}", err);
        }
    }
}

pub fn main(game_path: &Path) -> Result<()> {
    let game_data = read_game_data(game_path)?;
    let mut sound_image = SoundImageAdlib::new(&game_data.sound_image_adlib, SAMPLE_RATE)?;

    sound_image.init()?;
    sound_image.set_tune(9)?;

    let audio_callback = SoundImageAudio::new(sound_image);

    let sdl_context = sdl3::init()?;

    let spec = AudioSpec {
        freq: Some(SAMPLE_RATE as i32),
        channels: Some(2),
        format: Some(AudioFormat::S16LE),
    };

    let stream = sdl_context
        .audio()?
        .open_playback_stream(&spec, audio_callback)?;

    stream.resume()?;

    loop {
        let evt = sdl_context.event_pump()?.wait_event();

        if matches!(evt, sdl3::event::Event::Quit { .. }) {
            break;
        }
    }

    Ok(())
}
