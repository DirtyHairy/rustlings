use anyhow::{Result, anyhow};
use sdl3::audio::{AudioCallback, AudioFormat, AudioSpec, AudioStreamWithCallback};

use crate::{audio::SoundImageAdlib, game_data::GameData};

const SAMPLE_RATE: u32 = 44100;

pub struct AudioEngine {
    stream: AudioStreamWithCallback<SoundImageCallback>,
}

struct SoundImageCallback {
    sound_image: SoundImageAdlib,
    samples: Vec<i16>,
}

impl SoundImageCallback {
    fn new(sound_image: SoundImageAdlib) -> Self {
        Self {
            sound_image,
            samples: Vec::new(),
        }
    }
}

impl AudioCallback<i16> for SoundImageCallback {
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

impl AudioEngine {
    pub fn initialize(game_data: &GameData) -> Result<Self> {
        let mut sound_image = SoundImageAdlib::new(&game_data.sound_image_adlib, SAMPLE_RATE)?;

        sound_image.init()?;

        let audio_callback = SoundImageCallback::new(sound_image);
        let sdl_context = sdl3::init()?;

        let spec = AudioSpec {
            freq: Some(SAMPLE_RATE as i32),
            channels: Some(2),
            format: Some(AudioFormat::S16LE),
        };

        let stream = sdl_context
            .audio()?
            .open_playback_stream(&spec, audio_callback)?;

        Ok(Self { stream })
    }

    pub fn start_tune(&mut self, tune: u8) -> Result<()> {
        let mut callback = self
            .stream
            .lock()
            .ok_or_else(|| anyhow!("failed to lock audio stream"))?;

        callback.sound_image.set_tune(tune)?;
        drop(callback);

        self.stream.resume()?;

        Ok(())
    }

    pub fn start_fx(&mut self, fx: u8) -> Result<()> {
        let mut callback = self
            .stream
            .lock()
            .ok_or_else(|| anyhow!("failed to lock audio stream"))?;

        callback.sound_image.set_fx(fx)?;
        drop(callback);

        self.stream.resume()?;

        Ok(())
    }

    pub fn stop(&mut self) -> Result<()> {
        let mut callback = self
            .stream
            .lock()
            .ok_or_else(|| anyhow!("failed to lock audio stream"))?;

        callback.sound_image.stop()
    }
}
