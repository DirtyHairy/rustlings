use std::rc::Rc;

use anyhow::{Result, anyhow};
use rustlings::{
    game_data::{GameData, LevelParameters, NUM_LEVELS, decode_level_index},
    sdl::with_texture_canvas,
};
use sdl3::{
    keyboard::Keycode,
    pixels::PixelFormat,
    render::{Canvas, RenderTarget, Texture, TextureCreator},
    video::Window,
};

use crate::{
    code::code_for_level,
    geometry::Rect,
    scene::{Compositor, CursorType, MouseButton, Scene, SceneEvent},
    scenes::common::{
        FADEIN_MUSEC_MENU, FADEOUT_MUSEC_MENU, FadeController, TextGrid, draw_background,
    },
    state::{
        self, ChoiceDebrief, FadeState, GameState, GameStateGlobal, Scene::Briefing,
        SceneStateDebrief,
    },
};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 350;

const TEXTURE_ID_SCREEN: usize = 0;

pub struct SceneDebrief<'texture_creator> {
    global_state: GameStateGlobal,

    state: SceneStateDebrief,

    texture_screen: Texture<'texture_creator>,

    fade_controller: FadeController,
    level_parameters: LevelParameters,
}

impl<'texture_creator> SceneDebrief<'texture_creator> {
    pub fn new<T, U>(
        game_data: Rc<GameData>,
        global_state: GameStateGlobal,
        state: Option<(FadeState, SceneStateDebrief)>,
        canvas: &mut Canvas<U>,
        texture_creator: &'texture_creator TextureCreator<T>,
    ) -> Result<Self>
    where
        U: RenderTarget,
    {
        let texture_screen =
            texture_creator.create_texture_target(PixelFormat::RGBA8888, WIDTH, HEIGHT)?;

        let (fade_state, scene_state) = match state {
            Some((fade_state, scene_state)) => (Some(fade_state), scene_state),
            None => (None, SceneStateDebrief { choice: None }),
        };

        let level = game_data.resolve_level(global_state.current_level)?;

        let fade_controller =
            FadeController::new(fade_state, FADEIN_MUSEC_MENU, FADEOUT_MUSEC_MENU);

        let mut scene = Self {
            global_state,
            fade_controller,
            state: scene_state,
            texture_screen,
            level_parameters: level.parameters,
        };

        scene.draw_static(&game_data, canvas, texture_creator)?;

        Ok(scene)
    }

    fn level_solved(&self) -> bool {
        self.global_state.last_saved_percent >= self.level_parameters.percent_required()
    }

    fn game_complete(&self) -> bool {
        self.level_solved() && self.global_state.current_level == NUM_LEVELS - 1
    }

    fn next_level(&self) -> usize {
        (self.global_state.current_level + 1) % NUM_LEVELS
    }

    fn draw_static<T, U>(
        &mut self,
        game_data: &GameData,
        canvas: &mut Canvas<U>,
        texture_creator: &TextureCreator<T>,
    ) -> Result<()>
    where
        U: RenderTarget,
    {
        let mut text_grid = TextGrid::new(WIDTH, HEIGHT, game_data, texture_creator)?;

        if self.game_complete() {
            self.write_victory_message(&mut text_grid);
        } else {
            self.write_debrief(&mut text_grid);
        }

        with_texture_canvas(canvas, &mut self.texture_screen, |canvas| {
            draw_background(0, game_data, texture_creator, canvas)?;
            text_grid.render(canvas)?;

            Ok(())
        })
    }

    fn write_debrief(&self, text_grid: &mut TextGrid) {
        if self.global_state.last_time_remaining_seconds > 0 {
            text_grid.write(6, 1, "All lemmings accounted for.");
        } else {
            text_grid.write(12, 1, "Your time is up!");
        }

        let saved_required = self.level_parameters.percent_required();
        let saved_percent = self.global_state.last_saved_percent;

        text_grid.write(12, 3, &format!("You rescued {}%", saved_percent));
        text_grid.write(12, 4, &format!("You needed  {}%", saved_required));

        if saved_percent >= 100 {
            text_grid.write(2, 7, "Superb! You rescued every lemming on");
            text_grid.write(2, 8, "that level. Can you do it again....?");
        } else if saved_percent == 0 {
            text_grid.write(3, 7, "ROCK BOTTOM! I hope for your sake");
            text_grid.write(7, 8, "that you nuked that level.");
        } else if saved_percent < saved_required / 2 {
            text_grid.write(2, 7, "Better rethink your strategy before");
            text_grid.write(7, 8, "you try this level again!");
        } else if saved_percent < saved_required.saturating_sub(5) {
            text_grid.write(2, 7, "A little more practice on this level");
            text_grid.write(7, 8, "is definitely recommended.");
        } else if saved_percent < saved_required.saturating_sub(1) {
            text_grid.write(3, 7, "You got pretty close that time.");
            text_grid.write(2, 8, "Now try again for that few % extra");
        } else if saved_percent == saved_required.saturating_sub(1) {
            text_grid.write(1, 7, "OH NO, So near and yet so far (teehee)");
            text_grid.write(10, 8, "Maybe this time.....");
        } else if saved_percent == saved_required {
            text_grid.write(2, 7, "RIGHT ON. You can't get much closer");
            text_grid.write(3, 8, "than that. Let's try the next....");
        } else if saved_percent < saved_required + 20 {
            text_grid.write(1, 7, "That level seemed no problem to you on");
            text_grid.write(1, 8, "that attempt. Onto the next....");
        } else {
            text_grid.write(4, 7, "You totally stormed that level!");
            text_grid.write(1, 8, "Let's see if you can storm the next...");
        }

        if self.level_solved() {
            let (_, level_index) = decode_level_index(self.next_level());
            let code = code_for_level(
                self.next_level(),
                Some(saved_percent),
                Some(self.global_state.code_salt),
            )
            .expect("internal error during code generation");

            text_grid.write(
                4,
                14,
                &format!("Your Access Code for Level {}", level_index),
            );
            text_grid.write(12, 15, &format!("is {}", code));

            text_grid.write(1, 18, "Press left mouse button for next level");
        } else {
            text_grid.write(1, 18, "Press left mouse button to retry level");
        }

        text_grid.write(3, 19, "Press right mouse button for menu");
    }

    fn write_victory_message(&self, text_grid: &mut TextGrid) {
        text_grid.write(11, 3, "Congratulations!");
        text_grid.write(0, 8, "Everybody here at DMA Design salutes you");
        text_grid.write(0, 9, " as a MASTER Lemmings player. Not many");
        text_grid.write(0, 10, "people will complete the Mayhem levels,");
        text_grid.write(0, 11, "   you are definitely one of the elite");
        text_grid.write(0, 17, " Now hold your breath for the data disk");
        text_grid.write(5, 19, "Press mouse button to continue");
    }
}

impl<'texture_creator> Scene<'texture_creator> for SceneDebrief<'texture_creator> {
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
        true
    }

    fn set_is_fullscreen(&mut self, _is_fullscreen: bool) {}

    fn set_mouse_enabled(&mut self, _mouse_enabled: bool) {}

    fn cursor_type(&mut self) -> CursorType {
        CursorType::None
    }

    fn dispatch_event(&mut self, event: SceneEvent) {
        if self.state.choice.is_some() {
            return;
        }

        match event {
            SceneEvent::KeyDown {
                keycode: Keycode::Space | Keycode::Return | Keycode::KpEnter,
                ..
            }
            | SceneEvent::MouseDown(MouseButton::Left, _) => {
                self.fade_controller.start_fadeout();
                self.state.choice = Some(if self.game_complete() {
                    ChoiceDebrief::MainScreen
                } else {
                    ChoiceDebrief::Continue
                });
            }
            SceneEvent::KeyDown {
                keycode: Keycode::Escape,
                ..
            }
            | SceneEvent::MouseDown(MouseButton::Right, _) => {
                self.fade_controller.start_fadeout();
                self.state.choice = Some(ChoiceDebrief::MainScreen);
            }
            _ => (),
        }
    }

    fn tick(&mut self, _canvas: &mut Canvas<Window>, clock_musec: u64) -> Result<()> {
        self.fade_controller.tick(clock_musec);

        Ok(())
    }

    fn next_tick_at_musec(&self) -> Option<u64> {
        self.fade_controller.next_tick()
    }

    fn is_complete(&self) -> bool {
        self.fade_controller.fadeout_done()
    }

    fn texture(&mut self, id: usize) -> Result<&mut Texture<'texture_creator>> {
        match id {
            TEXTURE_ID_SCREEN => Ok(&mut self.texture_screen),
            _ => Err(anyhow!("no texture with ID {}", id)),
        }
    }

    fn register_layers(&self, compositor: &mut dyn Compositor) {
        compositor.add_layer(
            TEXTURE_ID_SCREEN,
            WIDTH,
            HEIGHT,
            Rect::new(0, 0, WIDTH, HEIGHT),
        );
    }

    fn draw(&mut self, _canvas: &mut Canvas<Window>) -> Result<bool> {
        Ok(false)
    }

    fn will_redraw(&self) -> bool {
        false
    }

    fn finish(self: Box<Self>) -> Option<GameState> {
        let next_global = GameStateGlobal {
            current_level: if self.level_solved() {
                self.next_level()
            } else {
                self.global_state.current_level
            },
            ..self.global_state
        };

        let new_state = match self.state.choice {
            Some(ChoiceDebrief::Continue) if self.fade_controller.fadeout_done() => GameState {
                global: next_global,
                scene: Briefing(None),
            },
            Some(ChoiceDebrief::MainScreen) if self.fade_controller.fadeout_done() => GameState {
                global: next_global,
                scene: state::Scene::MainScreen(None),
            },
            _ => GameState {
                global: self.global_state,
                scene: state::Scene::Debrief(Some((self.fade_controller.finish(), self.state))),
            },
        };

        Some(new_state)
    }
}
