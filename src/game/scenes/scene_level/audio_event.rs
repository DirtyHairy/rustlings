use rustlings::audio::AudioEngine;

use crate::state::AudioSetting;

#[derive(Default)]
enum StartTuneRequest {
    #[default]
    None,
    Start,
    Restart,
}

#[derive(Default)]
pub struct AudioEvent {
    start_tune: StartTuneRequest,
    play_fx: Option<u8>,

    tune_playing: bool,
}

impl AudioEvent {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn apply(&mut self, audio_setting: AudioSetting, tune: u8, audio_engine: &mut AudioEngine) {
        match self.start_tune {
            StartTuneRequest::Start => {
                if matches!(audio_setting, AudioSetting::All)
                    && let Err(err) = audio_engine.start_tune(tune)
                {
                    eprintln!("failed to start tune: {}", err);
                }

                self.tune_playing = true;
                self.start_tune = StartTuneRequest::None;
            }
            StartTuneRequest::Restart => {
                if self.tune_playing && matches!(audio_setting, AudioSetting::All) {
                    if let Err(err) = audio_engine.stop() {
                        eprintln!("failed to stop audio: {}", err);
                    }

                    if let Err(err) = audio_engine.start_tune(tune) {
                        eprintln!("failed to start tune: {}", err);
                    }
                }

                self.start_tune = StartTuneRequest::None;
            }
            StartTuneRequest::None => (),
        };

        if let Some(fx) = self.play_fx {
            if !matches!(audio_setting, AudioSetting::None)
                && let Err(err) = audio_engine.start_fx(fx)
            {
                eprintln!("failed to play effect: {}", err);
            }

            self.play_fx = None;
        }
    }

    pub fn start_tune(&mut self) {
        self.start_tune = StartTuneRequest::Start;
    }

    pub fn restart_tune(&mut self) {
        if !matches!(self.start_tune, StartTuneRequest::Start) {
            self.start_tune = StartTuneRequest::Restart;
        }
    }

    pub fn play_fx(&mut self, effect: u8) {
        self.play_fx = Some(effect);
    }
}
