use std::rc::Rc;

use anyhow::{Result, anyhow};
use rustlings::{
    game_data::{GameData, decode_level_index},
    sdl::with_texture_canvas,
};
use sdl3::{
    keyboard::Keycode,
    pixels::PixelFormat,
    render::{Texture, TextureCreator},
    video::Window,
};

use crate::{
    code::LevelCode,
    geometry::Rect,
    scene::{CursorType, Scene, SceneEvent},
    scenes::common::{
        BackgroundRenderer, FADEIN_MUSEC_MENU, FADEOUT_MUSEC_MENU, FadeController, TextGrid,
    },
    state::{self, CODE_LENGTH, FadeState, GameState, GameStateGlobal, SceneStateCodeEntry},
};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 350;

const TEXTURE_ID_SCREEN: usize = 0;

const CODE_X: u32 = 14;
const CODE_Y: u32 = 9;

const CURSOR_BLINK_INTERVAL_MUSEC: u64 = 350000;
const WAIT_AFTER_ENTER_MUSEC: u64 = 1000000;

pub struct SceneCodeEntry<'texture_creator> {
    clock_offset_musec: u64,

    state: SceneStateCodeEntry,
    global_state: GameStateGlobal,

    background_renderer: BackgroundRenderer<'texture_creator>,
    text_grid: TextGrid<'texture_creator>,
    fade_controller: FadeController,
    texture_screen: Texture<'texture_creator>,

    dirty: bool,
}

impl<'texture_creator> SceneCodeEntry<'texture_creator> {
    pub fn new<T>(
        game_data: Rc<GameData>,
        global_state: GameStateGlobal,
        state: Option<(FadeState, SceneStateCodeEntry)>,
        texture_creator: &'texture_creator TextureCreator<T>,
    ) -> Result<Self> {
        let texture_screen =
            texture_creator.create_texture_target(PixelFormat::RGBA8888, WIDTH, HEIGHT)?;

        let (fade_state, scene_state) = match state {
            Some((fade_state, scene_state)) => (Some(fade_state), scene_state),
            None => (
                None,
                SceneStateCodeEntry {
                    code: [' '; CODE_LENGTH],
                    ..Default::default()
                },
            ),
        };

        let background_renderer = BackgroundRenderer::new(&game_data, texture_creator)?;
        let fade_controller =
            FadeController::new(fade_state, FADEIN_MUSEC_MENU, FADEOUT_MUSEC_MENU);

        let mut text_grid = TextGrid::new(WIDTH, HEIGHT, &game_data, texture_creator)?;
        text_grid.write(14, 7, "Enter Code");

        Ok(Self {
            clock_offset_musec: scene_state.clock_musec,
            state: scene_state,
            global_state,
            background_renderer,
            text_grid,
            fade_controller,
            texture_screen,
            dirty: true,
        })
    }

    fn update_text(&mut self) {
        let cursor = self.state.code_entered_musec.is_none()
            && (self
                .state
                .clock_musec
                .saturating_sub(self.state.cursor_start_musec)
                / CURSOR_BLINK_INTERVAL_MUSEC)
                .is_multiple_of(2);

        for (i, code_char) in self.state.code.into_iter().enumerate() {
            let c = if cursor && self.state.cursor_pos == i {
                '_'
            } else if code_char == ' ' {
                '.'
            } else {
                code_char
            };

            self.text_grid.put_opaque(CODE_X + i as u32, CODE_Y, c)
        }

        if self.state.code_entered_musec.is_some() {
            if self.state.code_ok {
                let (rating, index) = decode_level_index(self.global_state.current_level);

                self.text_grid
                    .write(10, 11, &format!("Code for Level {}", index));
                self.text_grid.write(12, 13, &format!("Rating {}", rating));
            } else {
                self.text_grid.write(12, 11, "Incorrect Code");
            }
        }
    }

    fn enter_char(&mut self, c: char) {
        self.state.code[self.state.cursor_pos] = c;

        self.state.cursor_pos = (self.state.cursor_pos + 1).min(self.state.code.len() - 1);
        self.state.cursor_start_musec = self.state.clock_musec;
    }

    fn backspace(&mut self) {
        self.state.code[self.state.cursor_pos] = ' ';

        self.state.cursor_pos = self.state.cursor_pos.saturating_sub(1);
        self.state.cursor_start_musec = self.state.clock_musec;
    }

    fn enter(&mut self) {
        let code: String = self.state.code.iter().collect();

        if let Ok(decoded) = LevelCode::decode(&code) {
            self.state.code_ok = true;

            self.global_state.current_level = decoded.index;
            self.global_state.code_salt = decoded.salt;
        } else {
            self.state.code_ok = false;
        }

        self.state.code_entered_musec = Some(self.state.clock_musec);
    }
}

impl<'texture_crator> Scene<'texture_crator> for SceneCodeEntry<'texture_crator> {
    fn width(&self) -> u32 {
        WIDTH
    }

    fn height(&self) -> u32 {
        HEIGHT
    }

    fn opacity(&self) -> u8 {
        self.fade_controller.opacity()
    }

    fn emulate_right_mouse_buttom(&self) -> bool {
        false
    }

    fn set_is_fullscreen(&mut self, _is_fullscreen: bool) {}

    fn set_mouse_enabled(&mut self, _mouse_enabled: bool) {}

    fn cursor_type(&mut self) -> CursorType {
        CursorType::None
    }

    fn dispatch_event(&mut self, event: SceneEvent) {
        if self.state.code_entered_musec.is_some() {
            return;
        }

        match event {
            SceneEvent::KeyDown {
                keycode: Keycode::Escape,
                ..
            } => self.fade_controller.start_fadeout(),
            SceneEvent::KeyDown { keycode, .. } | SceneEvent::KeyDownRepeat { keycode, .. }
                if keycode as u8 >= b'a' && keycode as u8 <= b'z' =>
            {
                self.enter_char((keycode as u8 - 32) as char);
                self.dirty = true;
            }
            SceneEvent::KeyDown {
                keycode: Keycode::Backspace,
                ..
            }
            | SceneEvent::KeyDownRepeat {
                keycode: Keycode::Backspace,
                ..
            } => {
                self.backspace();
                self.dirty = true;
            }
            SceneEvent::KeyDown {
                keycode: Keycode::KpEnter | Keycode::Return,
                ..
            } => {
                self.enter();
                self.dirty = true;
            }
            _ => (),
        }
    }

    fn tick(
        &mut self,
        _canvas: &mut sdl3::render::Canvas<Window>,
        mut clock_musec: u64,
    ) -> Result<()> {
        self.fade_controller.tick(clock_musec);

        clock_musec += self.clock_offset_musec;

        let clock_old = self.state.clock_musec;
        self.state.clock_musec = clock_musec;

        if self.state.code_entered_musec.is_none()
            && clock_old.saturating_sub(self.state.cursor_start_musec) / CURSOR_BLINK_INTERVAL_MUSEC
                != self
                    .state
                    .clock_musec
                    .saturating_sub(self.state.cursor_start_musec)
                    / CURSOR_BLINK_INTERVAL_MUSEC
        {
            self.dirty = true;
        }

        if let Some(code_entered_musec) = self.state.code_entered_musec
            && self.state.clock_musec.saturating_sub(code_entered_musec) >= WAIT_AFTER_ENTER_MUSEC
        {
            self.fade_controller.start_fadeout();
        }

        Ok(())
    }

    fn next_tick_at_musec(&self) -> Option<u64> {
        let next_tick_fade = self
            .fade_controller
            .next_tick()
            .map(|tick| tick + self.clock_offset_musec);

        let next_tick = if self.fade_controller.fadeout_started() {
            None
        } else if let Some(code_entered_musec) = self.state.code_entered_musec {
            Some(code_entered_musec + WAIT_AFTER_ENTER_MUSEC)
        } else {
            Some(
                self.state.cursor_start_musec
                    + self
                        .state
                        .clock_musec
                        .saturating_sub(self.state.cursor_start_musec)
                        .next_multiple_of(CURSOR_BLINK_INTERVAL_MUSEC),
            )
        };

        [next_tick_fade, next_tick]
            .into_iter()
            .flatten()
            .min()
            .map(|tick| tick.saturating_sub(self.clock_offset_musec))
    }

    fn is_complete(&self) -> bool {
        self.fade_controller.fadeout_done()
    }

    fn texture(&mut self, id: usize) -> Result<&mut Texture<'texture_crator>> {
        match id {
            TEXTURE_ID_SCREEN => Ok(&mut self.texture_screen),
            _ => Err(anyhow!("invalid texture ID {}", id)),
        }
    }

    fn register_layers(&self, compositor: &mut dyn crate::scene::Compositor) {
        compositor.add_layer(
            TEXTURE_ID_SCREEN,
            WIDTH,
            HEIGHT,
            Rect::new(0, 0, WIDTH, HEIGHT),
        );
    }

    fn draw(&mut self, canvas: &mut sdl3::render::Canvas<Window>) -> Result<bool> {
        if !self.dirty {
            return Ok(false);
        }

        self.update_text();

        with_texture_canvas(canvas, &mut self.texture_screen, |canvas| {
            self.background_renderer.render(0, canvas)?;
            self.text_grid.render(canvas)?;

            Ok(())
        })?;

        self.dirty = false;

        Ok(true)
    }

    fn will_redraw(&self) -> bool {
        self.dirty
    }

    fn finish(self: Box<Self>) -> Option<GameState> {
        if self.fade_controller.fadeout_done() {
            Some(GameState {
                global: self.global_state,
                scene: state::Scene::MainScreen(None),
            })
        } else {
            Some(GameState {
                global: self.global_state,
                scene: state::Scene::CodeEntry(Some((self.fade_controller.finish(), self.state))),
            })
        }
    }
}
