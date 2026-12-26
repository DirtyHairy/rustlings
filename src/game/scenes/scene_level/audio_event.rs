use rustlings::audio::AudioEngine;

use crate::state::AudioSetting;

#[derive(Default)]
pub struct AudioEvent {
    pub start_tune: bool,
    pub play_fx: Option<u8>,
}

impl AudioEvent {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn apply(&self, audio_setting: AudioSetting, tune: u8, audio_engine: &mut AudioEngine) {
        if self.start_tune
            && matches!(audio_setting, AudioSetting::All)
            && let Err(err) = audio_engine.start_tune(tune)
        {
            println!("failed to start tune: {}", err);
        }

        if let Some(fx) = self.play_fx
            && !matches!(audio_setting, AudioSetting::None)
            && let Err(err) = audio_engine.start_fx(fx)
        {
            println!("failed to play effect: {}", err);
        }
    }

    pub fn start_tune(&mut self) {
        self.start_tune = true;
    }

    pub fn play_fx(&mut self, effect: u8) {
        self.play_fx = Some(effect);
    }
}
