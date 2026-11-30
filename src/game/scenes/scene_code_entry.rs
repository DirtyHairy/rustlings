use std::rc::Rc;

use anyhow::{Result, anyhow};
use rustlings::{game_data::GameData, sdl::with_texture_canvas};
use sdl3::{
    keyboard::Keycode,
    pixels::PixelFormat,
    render::{Texture, TextureCreator},
    video::Window,
};

use crate::{
    geometry::Rect,
    scene::{CursorType, Scene, SceneEvent},
    scenes::common::{BackgroundRenderer, FADEIN_MUSEC_MENU, FADEOUT_MUSEC_MENU, FadeController},
    state::{
        self, FadeState, GameState, GameStateGlobal, SceneCodeEntryState, SceneStateCodeEntry,
    },
};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 350;

const TEXTURE_ID_SCREEN: usize = 0;

pub struct SceneCodeEntry<'texture_creator> {
    clock_offset_musec: u64,

    state: SceneStateCodeEntry,
    global_state: GameStateGlobal,

    background_renderer: BackgroundRenderer<'texture_creator>,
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
                    clock_musec: 0,
                    state: SceneCodeEntryState::Entry,
                    state_entered_musec: 0,
                },
            ),
        };

        let background_renderer = BackgroundRenderer::new(&game_data, texture_creator)?;
        let fade_controller =
            FadeController::new(fade_state, FADEIN_MUSEC_MENU, FADEOUT_MUSEC_MENU);

        Ok(Self {
            clock_offset_musec: scene_state.clock_musec,
            state: scene_state,
            global_state,
            background_renderer,
            fade_controller,
            texture_screen,
            dirty: true,
        })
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
        match event {
            SceneEvent::KeyDown {
                keycode: Keycode::Escape,
                ..
            } => self.fade_controller.start_fadeout(),
            _ => (),
        }
    }

    fn tick(&mut self, _canvas: &mut sdl3::render::Canvas<Window>, clock_musec: u64) -> Result<()> {
        self.fade_controller.tick(clock_musec);

        Ok(())
    }

    fn next_tick_at_musec(&self) -> Option<u64> {
        self.fade_controller.next_tick()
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

        with_texture_canvas(canvas, &mut self.texture_screen, |canvas| {
            self.background_renderer.render(0, canvas)?;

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
