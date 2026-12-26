use std::{
    io::{Write, stdout},
    path::Path,
};

use anyhow::Result;
use crossterm::{
    ExecutableCommand, QueueableCommand, cursor, event,
    style::{self, StyledContent, Stylize},
    terminal,
};
use rustlings::{audio::AudioEngine, game_data::read_game_data};

struct Cli {
    audio_engine: AudioEngine,
    selected_tune: u8,
    selected_fx: u8,
    volume: u8,
}

const INPUT_POS_X: u16 = 0;
const INPUT_POS_Y: u16 = 7;

const TUNE_NAMES: &[&str] = &[
    "[none]",
    "Awesome",
    "BeastI",
    "BeastII",
    "CanCan",
    "Doggie",
    "Lemming1",
    "Lemming2",
    "Lemming3",
    "Menace",
    "Mountain",
    "Ten Lemmings",
    "Tim1",
    "Tim2",
    "Tim3",
    "Tim4",
    "Tim5",
    "Tim6",
    "Tim7",
    "Tim8",
    "Tim9",
    "Tim10",
];

fn bold(text: &str) -> StyledContent<&str> {
    style::style(text).attribute(style::Attribute::Bold)
}

impl Cli {
    fn new(audio_engine: AudioEngine) -> Self {
        Self {
            audio_engine,
            selected_tune: 0,
            selected_fx: 0,
            volume: 255,
        }
    }

    fn redraw(&mut self) -> Result<()> {
        stdout()
            .queue(terminal::Clear(terminal::ClearType::All))?
            .queue(cursor::MoveTo(0, 0))?
            .queue(style::Print(format!(
                "selected tune: {} - {}",
                self.selected_tune, TUNE_NAMES[self.selected_tune as usize]
            )))?
            .queue(cursor::MoveToNextLine(1))?
            .queue(style::Print(format!(
                "selected effect: {}",
                self.selected_fx
            )))?
            .queue(cursor::MoveToNextLine(1))?
            .queue(style::Print(format!("volume: {}", self.volume)))?
            .queue(style::Print(if self.audio_engine.is_paused() {
                " , playback paused"
            } else {
                ""
            }))?
            .queue(cursor::MoveToNextLine(2))?
            .queue(style::Print(format!(
                "{}: change tune, {}: change effect, {}: change volume",
                bold("up/down"),
                bold("left/right"),
                bold("+/-")
            )))?
            .queue(cursor::MoveToNextLine(1))?
            .queue(style::Print(format!(
                "{}: stop, {}: restart, {}: play effect, {}: pause / resume, {}: quit",
                bold("s"),
                bold("r"),
                bold("x"),
                bold("p"),
                bold("q")
            )))?
            .queue(cursor::MoveTo(INPUT_POS_X, INPUT_POS_Y))?
            .flush()?;

        Ok(())
    }

    fn restart_tune(&mut self) -> Result<()> {
        self.audio_engine.stop()?;
        self.audio_engine.start_tune(self.selected_tune)?;

        Ok(())
    }

    fn run(&mut self) -> Result<()> {
        terminal::enable_raw_mode()?;

        self.redraw()?;

        loop {
            #[allow(clippy::single_match)]
            match event::read()? {
                event::Event::Key(event::KeyEvent {
                    code,
                    kind: event::KeyEventKind::Press | event::KeyEventKind::Repeat,
                    ..
                }) => match code {
                    event::KeyCode::Up => {
                        self.selected_tune = self.selected_tune.wrapping_add(1);
                        if self.selected_tune as usize >= TUNE_NAMES.len() {
                            self.selected_tune = 0;
                        }

                        self.restart_tune()?;
                        self.redraw()?;
                    }
                    event::KeyCode::Down => {
                        if self.selected_tune == 0 {
                            self.selected_tune = TUNE_NAMES.len() as u8 - 1;
                        } else {
                            self.selected_tune -= 1;
                        }

                        self.restart_tune()?;
                        self.redraw()?;
                    }
                    event::KeyCode::Left => {
                        self.selected_fx = self.selected_fx.wrapping_sub(1);
                        self.redraw()?;
                    }
                    event::KeyCode::Right => {
                        self.selected_fx = self.selected_fx.wrapping_add(1);
                        self.redraw()?;
                    }
                    event::KeyCode::Char('+') => {
                        self.volume = self.volume.saturating_add(16);
                        self.audio_engine.set_volume(self.volume)?;
                        self.redraw()?;
                    }
                    event::KeyCode::Char('-') => {
                        self.volume = self.volume.saturating_sub(16);
                        self.audio_engine.set_volume(self.volume)?;
                        self.redraw()?;
                    }
                    event::KeyCode::Char('s') => self.audio_engine.stop()?,
                    event::KeyCode::Char('r') => self.restart_tune()?,
                    event::KeyCode::Char('x') => self.audio_engine.start_fx(self.selected_fx)?,
                    event::KeyCode::Char('p') => {
                        if self.audio_engine.is_paused() {
                            self.audio_engine.resume()?;
                        } else {
                            self.audio_engine.pause()?;
                        }

                        self.redraw()?;
                    }
                    event::KeyCode::Char('q') => break,
                    _ => (),
                },
                _ => (),
            }
        }

        terminal::disable_raw_mode()?;
        stdout().execute(cursor::MoveTo(INPUT_POS_X, INPUT_POS_Y))?;

        Ok(())
    }
}

pub fn main(game_path: &Path) -> Result<()> {
    let game_data = read_game_data(game_path)?;
    let sdl_context = sdl3::init()?;

    Cli::new(AudioEngine::initialize(&sdl_context, &game_data)).run()?;

    drop(sdl_context);
    Ok(())
}
