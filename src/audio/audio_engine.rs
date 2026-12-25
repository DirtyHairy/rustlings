use std::time::Instant;

use anyhow::{Result, anyhow};
use sdl3::audio::{AudioCallback, AudioFormat, AudioSpec, AudioStreamWithCallback};

use crate::{audio::SoundImageAdlib, game_data::GameData};

const SAMPLE_RATE: u32 = 44100;
const PAUSE_AFTER_MSEC: u128 = 10;

pub struct AudioEngine {
    stream: AudioStreamWithCallback<SoundImageCallback>,
    paused: bool,
}

struct SoundImageCallback {
    sound_image: SoundImageAdlib,
    samples: Vec<i16>,
    stopped_at: Option<Instant>,
}

impl SoundImageCallback {
    fn new(sound_image: SoundImageAdlib) -> Self {
        Self {
            sound_image,
            samples: Vec::new(),
            stopped_at: None,
        }
    }
}

impl AudioCallback<i16> for SoundImageCallback {
    fn callback(&mut self, stream: &mut sdl3::audio::AudioStream, requested: i32) {
        let requested = requested.max(0) as usize;

        if self.samples.len() < requested {
            self.samples.resize(requested, 0);
        }

        if let Some(stopped_at) = self.stopped_at
            && Instant::now()
                .saturating_duration_since(stopped_at)
                .as_millis()
                >= PAUSE_AFTER_MSEC
        {
            self.samples[0..requested].fill(0);

            if let Err(err) = stream.pause() {
                println!("failed to pause stream: {}", err);
            }
        } else {
            if let Err(err) = self
                .sound_image
                .generate_samples(&mut self.samples[0..requested])
            {
                println!("failed to render audio: {}", err);
            }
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

        Ok(Self {
            stream,
            paused: false,
        })
    }

    pub fn start_tune(&mut self, tune: u8) -> Result<()> {
        let mut callback = self
            .stream
            .lock()
            .ok_or_else(|| anyhow!("failed to lock audio stream"))?;

        callback.stopped_at = None;
        callback.sound_image.set_tune(tune)?;

        drop(callback);

        if !self.paused {
            self.stream.resume()?;
        }

        Ok(())
    }

    pub fn start_fx(&mut self, fx: u8) -> Result<()> {
        let mut callback = self
            .stream
            .lock()
            .ok_or_else(|| anyhow!("failed to lock audio stream"))?;

        callback.stopped_at = None;
        callback.sound_image.set_fx(fx)?;

        drop(callback);

        if !self.paused {
            self.stream.resume()?;
        }

        Ok(())
    }

    pub fn stop(&mut self) -> Result<()> {
        let mut callback = self
            .stream
            .lock()
            .ok_or_else(|| anyhow!("failed to lock audio stream"))?;

        callback.stopped_at = Some(Instant::now());
        callback.sound_image.stop()
    }

    pub fn pause(&mut self) -> Result<()> {
        self.paused = true;
        self.stream.pause()?;

        Ok(())
    }

    pub fn resume(&mut self) -> Result<()> {
        self.paused = false;

        let callback = self
            .stream
            .lock()
            .ok_or_else(|| anyhow!("failed to lock audio stream"))?;

        let stopped = callback.stopped_at.is_some();
        drop(callback);

        if !stopped {
            self.stream.resume()?;
        }

        Ok(())
    }

    pub fn set_volume(&mut self, volume: u8) -> Result<()> {
        self.stream.set_gain((volume as f32) / 255.)?;

        Ok(())
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }
}
