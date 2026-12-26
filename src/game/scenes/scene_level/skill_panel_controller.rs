use std::time::Instant;

use bitflags::bitflags;
use rustlings::{
    audio::EFFECT_SELECT_SKILL,
    game_data::{Level, SCREEN_HEIGHT, SKILL_PANEL_HEIGHT, SKILL_TILE_WIDTH, Skill},
};
use sdl3::keyboard::Keycode;
use strum::EnumCount;

use crate::{
    scene::{MouseButton, MouseCoordinates, SceneEvent},
    scenes::scene_level::audio_event::AudioEvent,
    state::{ArmageddonState, SceneStateLevel},
};

bitflags! {
    #[derive( Clone, Copy, Default )]
    struct InteractionSource: u32 {
        const KEYBOARD = 0x01;
        const MOUSE = 0x02;
    }
}

#[derive(Default)]
pub struct SkillPanelController {
    incrementing: InteractionSource,
    incremented: u32,

    decrementing: InteractionSource,
    decremented: u32,

    release_rate_min: u32,

    last_armageddon_trigger_at: Option<Instant>,
}

const ARGMAGEDDON_TIMEOUT_MSEC: u128 = 250;
const SKILL_PANEL_Y: u32 = SCREEN_HEIGHT - SKILL_PANEL_HEIGHT;

fn set_skill(state: &mut SceneStateLevel, skill: Skill, audio_event: &mut AudioEvent) {
    state.selected_skill = skill;
    audio_event.play_fx(EFFECT_SELECT_SKILL);
}

impl SkillPanelController {
    pub fn new(level: &Level) -> Self {
        Self {
            release_rate_min: level.parameters.release_rate,
            ..Default::default()
        }
    }

    pub fn dispatch_event(
        &mut self,
        event: SceneEvent,
        state: &mut SceneStateLevel,
        audio_event: &mut AudioEvent,
    ) -> bool {
        match event {
            SceneEvent::MouseDown(MouseButton::Left, MouseCoordinates { x, y, .. }) => {
                self.handle_mouse_down(state, x, y, audio_event)
            }
            SceneEvent::MouseUp(MouseButton::Left, _) => self.handle_mouse_up(state),
            SceneEvent::KeyDown { keycode, .. } => match keycode {
                Keycode::Plus => {
                    self.start_increment(InteractionSource::KEYBOARD);
                    false
                }
                Keycode::Minus => {
                    self.start_decrement(InteractionSource::KEYBOARD);
                    false
                }
                Keycode::_1 => {
                    set_skill(state, Skill::from_repr(0).unwrap(), audio_event);
                    true
                }
                Keycode::_2 => {
                    set_skill(state, Skill::from_repr(1).unwrap(), audio_event);
                    true
                }
                Keycode::_3 => {
                    set_skill(state, Skill::from_repr(2).unwrap(), audio_event);
                    true
                }
                Keycode::_4 => {
                    set_skill(state, Skill::from_repr(3).unwrap(), audio_event);
                    true
                }
                Keycode::_5 => {
                    set_skill(state, Skill::from_repr(4).unwrap(), audio_event);
                    true
                }
                Keycode::_6 => {
                    set_skill(state, Skill::from_repr(5).unwrap(), audio_event);
                    true
                }
                Keycode::_7 => {
                    set_skill(state, Skill::from_repr(6).unwrap(), audio_event);
                    true
                }
                Keycode::_8 => {
                    set_skill(state, Skill::from_repr(7).unwrap(), audio_event);
                    true
                }
                Keycode::P => {
                    state.paused = !state.paused;
                    true
                }
                Keycode::A => {
                    self.trigger_armageddon(state);
                    false
                }
                _ => false,
            },
            SceneEvent::KeyUp { keycode, .. } => match keycode {
                Keycode::Plus => {
                    self.stop_increment(state, InteractionSource::KEYBOARD);
                    true
                }
                Keycode::Minus => {
                    self.stop_decrement(state, InteractionSource::KEYBOARD);
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }

    pub fn tick(&mut self, state: &mut SceneStateLevel) -> bool {
        if !self.incrementing.is_empty() {
            self.increase_release(state);
        }

        if !self.decrementing.is_empty() {
            self.decrement_release(state);
        }

        !(self.incrementing.is_empty() && self.decrementing.is_empty())
    }

    pub fn needs_tick(&self) -> bool {
        !(self.incrementing.is_empty() && self.decrementing.is_empty())
    }

    fn handle_mouse_down(
        &mut self,
        state: &mut SceneStateLevel,
        x: u32,
        y: u32,
        audio_event: &mut AudioEvent,
    ) -> bool {
        const ORDERED_SKILLS: [Skill; Skill::COUNT] = [
            Skill::Climber,
            Skill::Floater,
            Skill::Bomber,
            Skill::Blocker,
            Skill::Builder,
            Skill::Basher,
            Skill::Miner,
            Skill::Digger,
        ];

        if y < SKILL_PANEL_Y + 16 {
            return false;
        }

        let tile_index = x / SKILL_TILE_WIDTH;

        match tile_index {
            0 => {
                self.start_decrement(InteractionSource::MOUSE);
                false
            }
            1 => {
                self.start_increment(InteractionSource::MOUSE);
                false
            }
            2..10 => {
                set_skill(
                    state,
                    ORDERED_SKILLS[(tile_index - 2) as usize],
                    audio_event,
                );
                true
            }
            10 => {
                state.paused = !state.paused;
                true
            }
            11 => {
                self.trigger_armageddon(state);
                false
            }
            _ => false,
        }
    }

    fn handle_mouse_up(&mut self, state: &mut SceneStateLevel) -> bool {
        let mut redraw = false;

        redraw |= self.stop_decrement(state, InteractionSource::MOUSE);
        redraw |= self.stop_increment(state, InteractionSource::MOUSE);

        redraw
    }

    fn trigger_armageddon(&mut self, state: &mut SceneStateLevel) {
        if state.armageddon.is_some() {
            return;
        }

        let now = Instant::now();

        if let Some(last_trigger) = self.last_armageddon_trigger_at
            && now.duration_since(last_trigger).as_millis() <= ARGMAGEDDON_TIMEOUT_MSEC
        {
            state.armageddon = Some(ArmageddonState { nuking: true })
        } else {
            self.last_armageddon_trigger_at = Some(now);
        }
    }

    fn start_increment(&mut self, source: InteractionSource) {
        if self.incrementing.is_empty() {
            self.incremented = 0;
        }

        self.incrementing.insert(source);
    }

    fn stop_increment(&mut self, state: &mut SceneStateLevel, source: InteractionSource) -> bool {
        let was_incrementing = self.incrementing;
        self.incrementing.remove(source);

        if !was_incrementing.is_empty() && self.incrementing.is_empty() && self.incremented == 0 {
            self.increase_release(state);
            true
        } else {
            false
        }
    }

    fn start_decrement(&mut self, source: InteractionSource) {
        if self.decrementing.is_empty() {
            self.decremented = 0;
        }

        self.decrementing.insert(source);
    }

    fn stop_decrement(&mut self, state: &mut SceneStateLevel, source: InteractionSource) -> bool {
        let was_decrementing = self.decrementing;
        self.decrementing.remove(source);

        if !was_decrementing.is_empty() && self.decrementing.is_empty() && self.decremented == 0 {
            self.decrement_release(state);
            true
        } else {
            false
        }
    }

    fn increase_release(&mut self, state: &mut SceneStateLevel) {
        state.release_rate = state.release_rate.saturating_add(1).min(99);
        self.incremented = self.incremented.saturating_add(1);
    }

    fn decrement_release(&mut self, state: &mut SceneStateLevel) {
        state.release_rate = state
            .release_rate
            .saturating_sub(1)
            .max(self.release_rate_min);

        self.decremented = self.decremented.saturating_add(1);
    }
}
