use std::rc::Rc;

use anyhow::{Result, anyhow};
use rustlings::{
    game_data::{
        self, ENGINE_TICKS_PER_SECOND, GameData, LEVEL_HEIGHT, LEVEL_WIDTH, Level, NUM_LEVELS,
        decode_level_index, file::ground::InteractionType,
    },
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
    geometry,
    scene::{CursorType, MouseButton, Scene, SceneEvent},
    scenes::common::{
        FADEIN_MUSEC_MENU, FADEOUT_MUSEC_MENU, FadeController, LevelRenderer, TextGrid,
        draw_background,
    },
    state::{
        self, ChoiceBriefing, FadeState, GameState, GameStateGlobal, ObjectState,
        SceneStateBriefing,
    },
    timing::RenderConfiguration,
};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 350;
const BACKGROUND_START: u32 = 78;

const TEXTURE_ID_SCREEN: usize = 0;
const TEXTURE_ID_LEVEL: usize = 1;

struct Object {
    animate: bool,
    first_frame: usize,
    animation_frames: usize,
}

impl Object {
    fn new(object: &game_data::Object, level: &Level, game_data: &GameData) -> Result<Self> {
        let info = game_data.resolve_object(object.id as usize, level.graphics_set as usize)?;

        let animate = info.animation_loops && info.interaction_type != InteractionType::Entrance;

        let first_frame = if info.interaction_type == InteractionType::Entrance {
            info.animation_start
        } else {
            0
        };

        Ok(Object {
            animate,
            first_frame,
            animation_frames: info.animation_end,
        })
    }
}

impl From<&Object> for ObjectState {
    fn from(object: &Object) -> Self {
        ObjectState {
            triggered: false,
            frame: object.first_frame,
        }
    }
}

pub struct SceneBriefing<'texture_creator> {
    global_state: GameStateGlobal,

    texture_screen: Texture<'texture_creator>,
    needs_level_draw: bool,

    state: SceneStateBriefing,
    level: Level,
    objects: Vec<Object>,
    clock_offset_musec: u64,

    level_renderer: LevelRenderer<'texture_creator>,
    fade_controller: FadeController,
}

impl<'texture_creator> SceneBriefing<'texture_creator> {
    pub fn new<T, U>(
        game_data: Rc<GameData>,
        global_state: GameStateGlobal,
        state: Option<(FadeState, Option<SceneStateBriefing>)>,
        render_configuration: &RenderConfiguration,
        canvas: &mut Canvas<U>,
        texture_creator: &'texture_creator TextureCreator<T>,
    ) -> Result<Self>
    where
        U: RenderTarget,
    {
        let texture_screen =
            texture_creator.create_texture_target(PixelFormat::RGBA8888, WIDTH, HEIGHT)?;

        let level = game_data.resolve_level(global_state.current_level)?;
        let objects: Vec<Object> = level
            .objects
            .iter()
            .map(|o| Object::new(o, &level, &game_data))
            .collect::<Result<_>>()?;

        let (fade_state, scene_state) = state.unzip();
        let mut scene_state = scene_state.flatten().unwrap_or_else(|| SceneStateBriefing {
            tick_duration_musec: 0,
            clock_musec: 0,
            choice: None,
            objects: objects.iter().map(|o| o.into()).collect(),
        });

        scene_state.update_tick_duration_musec(
            render_configuration.clamped_tick_duration_musec(ENGINE_TICKS_PER_SECOND),
        );

        let terrain = game_data.compose_terrain(&level)?;
        let level_renderer =
            LevelRenderer::new(&level, &terrain, Rc::clone(&game_data), texture_creator)?;

        let fade_controller =
            FadeController::new(fade_state, FADEIN_MUSEC_MENU, FADEOUT_MUSEC_MENU);

        let mut scene = Self {
            clock_offset_musec: scene_state.clock_musec,

            global_state,
            needs_level_draw: true,

            texture_screen,

            level,
            state: scene_state,
            objects,

            level_renderer,
            fade_controller,
        };

        scene.log_level();
        scene.draw_static(&game_data, canvas, texture_creator)?;

        Ok(scene)
    }

    fn log_level(&self) {
        let code = code_for_level(self.global_state.current_level, None, None).unwrap();
        let (rating, index) = decode_level_index(self.global_state.current_level);

        println!(
            "Rating {}, level {}: {}",
            rating, index, self.level.parameters.name
        );
        println!("Code: {}", code);
        println!();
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
        self.write_briefing(&mut text_grid);

        with_texture_canvas(canvas, &mut self.texture_screen, |canvas| {
            draw_background(BACKGROUND_START, game_data, texture_creator, canvas)?;
            text_grid.render(canvas)?;

            Ok(())
        })
    }

    fn draw_level(&mut self, canvas: &mut Canvas<Window>) -> Result<bool> {
        if !self.needs_level_draw {
            return Ok(false);
        }

        self.level_renderer
            .draw(&self.state.objects, None, canvas)?;

        self.needs_level_draw = false;

        Ok(true)
    }

    fn write_briefing(&self, grid: &mut TextGrid) {
        let level = &self.level;

        let (difficulty, index) = decode_level_index(self.global_state.current_level);
        let name_indent = (40_u32.saturating_sub(level.parameters.name.len() as u32) / 2).max(9);

        grid.write(0, 5, &format!("Level {}", index));
        grid.write(name_indent, 5, &level.parameters.name);
        grid.write(
            10,
            8,
            &format!("Number of Lemmings {}", level.parameters.released),
        );
        grid.write(
            10,
            10,
            &format!(
                "{:4} To Be Saved",
                format!("{}%", level.parameters.percent_required())
            ),
        );
        grid.write(
            10,
            12,
            &format!("Release Rate {}", level.parameters.release_rate),
        );
        grid.write(
            10,
            14,
            &format!("Time {} Minutes", level.parameters.time_limit),
        );
        grid.write(10, 16, &format!("Rating  {}", difficulty));
        grid.write(5, 19, "Press mouse button to continue");
    }
}

impl<'texture_creator> Scene<'texture_creator> for SceneBriefing<'texture_creator> {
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

    fn dispatch_event(&mut self, event: crate::scene::SceneEvent) {
        if self.state.choice.is_some() {
            return;
        }

        match event {
            SceneEvent::KeyDown {
                keycode: Keycode::PageUp,
                ..
            } => {
                self.state.choice = Some(ChoiceBriefing::PreviousLevel);
            }
            SceneEvent::KeyDown {
                keycode: Keycode::PageDown,
                ..
            } => self.state.choice = Some(ChoiceBriefing::NextLevel),
            SceneEvent::KeyDown {
                keycode: Keycode::Space | Keycode::Return | Keycode::KpEnter,
                ..
            }
            | SceneEvent::MouseDown(MouseButton::Left, _) => {
                self.fade_controller.start_fadeout();
                self.state.choice = Some(ChoiceBriefing::Launch);
            }
            SceneEvent::KeyDown {
                keycode: Keycode::Escape,
                ..
            }
            | SceneEvent::MouseDown(MouseButton::Right, _) => {
                self.fade_controller.start_fadeout();
                self.state.choice = Some(ChoiceBriefing::MainScreen);
            }
            _ => (),
        };
    }

    fn tick(&mut self, _canvas: &mut Canvas<Window>, mut clock_musec: u64) -> Result<()> {
        self.fade_controller.tick(clock_musec);

        clock_musec += self.clock_offset_musec;

        let clock_musec_old = self.state.clock_musec;
        self.state.clock_musec = clock_musec;

        let engine_ticks_old = clock_musec_old / self.state.tick_duration_musec;
        let engine_ticks = clock_musec / self.state.tick_duration_musec;

        let delta = engine_ticks.saturating_sub(engine_ticks_old) as usize;
        if delta > 0 {
            for (object_state, object) in self.state.objects.iter_mut().zip(&self.objects) {
                if !object.animate {
                    continue;
                }

                object_state.frame = (object_state.frame + delta) % (object.animation_frames);
            }

            self.needs_level_draw = true;
        }

        Ok(())
    }

    fn next_tick_at_musec(&self) -> Option<u64> {
        let mut next_tick =
            (self.state.clock_musec + 1).next_multiple_of(self.state.tick_duration_musec);

        if let Some(next_tick_fade) = self.fade_controller.next_tick() {
            next_tick = next_tick.min(next_tick_fade + self.clock_offset_musec);
        }

        Some(next_tick.saturating_sub(self.clock_offset_musec))
    }

    fn is_complete(&self) -> bool {
        self.state.choice.is_some()
            && (!self.fade_controller.fadeout_started() || self.fade_controller.fadeout_done())
    }

    fn texture(&mut self, id: usize) -> Result<&mut sdl3::render::Texture<'texture_creator>> {
        match id {
            TEXTURE_ID_SCREEN => Ok(&mut self.texture_screen),
            TEXTURE_ID_LEVEL => Ok(self.level_renderer.texture()),
            _ => Err(anyhow!("no texture with ID {}", id)),
        }
    }

    fn register_layers(&self, compositor: &mut dyn crate::scene::Compositor) {
        compositor.add_layer(
            TEXTURE_ID_SCREEN,
            WIDTH,
            HEIGHT,
            geometry::Rect {
                x: 0,
                y: 0,
                width: WIDTH,
                height: HEIGHT,
            },
        );

        let level_width_scaled = (LEVEL_WIDTH * 2) / 5;
        let level_height_scaled = (LEVEL_HEIGHT * 2) / 5;
        let preview_x = WIDTH.saturating_sub(level_width_scaled) / 2;
        let preview_y = BACKGROUND_START.saturating_sub(level_height_scaled) / 2;
        compositor.add_layer(
            TEXTURE_ID_LEVEL,
            LEVEL_WIDTH,
            LEVEL_HEIGHT,
            geometry::Rect {
                x: preview_x as i32,
                y: preview_y as i32,
                width: level_width_scaled,
                height: level_height_scaled,
            },
        );
    }

    fn draw(&mut self, canvas: &mut Canvas<Window>) -> Result<bool> {
        let level_draw = self.draw_level(canvas)?;

        Ok(level_draw)
    }

    fn will_redraw(&self) -> bool {
        self.needs_level_draw
    }

    fn finish(self: Box<Self>) -> Option<GameState> {
        let new_state = match self.state.choice {
            Some(ChoiceBriefing::Launch) if self.fade_controller.fadeout_done() => GameState {
                global: self.global_state,
                scene: state::Scene::Level(None),
            },
            Some(ChoiceBriefing::MainScreen) if self.fade_controller.fadeout_done() => GameState {
                global: self.global_state,
                scene: state::Scene::MainScreen(None),
            },
            Some(ChoiceBriefing::NextLevel) => GameState {
                global: GameStateGlobal {
                    current_level: (self.global_state.current_level + 1) % NUM_LEVELS,
                    ..self.global_state
                },
                scene: state::Scene::Briefing(Some((self.fade_controller.finish(), None))),
            },
            Some(ChoiceBriefing::PreviousLevel) => GameState {
                global: GameStateGlobal {
                    current_level: (self.global_state.current_level + NUM_LEVELS - 1) % NUM_LEVELS,
                    ..self.global_state
                },
                scene: state::Scene::Briefing(Some((self.fade_controller.finish(), None))),
            },
            _ => GameState {
                global: self.global_state,
                scene: state::Scene::Briefing(Some((
                    self.fade_controller.finish(),
                    Some(self.state),
                ))),
            },
        };

        Some(new_state)
    }
}
