use std::rc::Rc;

use anyhow::Result;
use rustlings::{audio::AudioEngine, game_data::GameData};
use sdl3::{
    render::{Canvas, TextureCreator},
    video::Window,
};

use crate::{
    scene::Scene,
    scenes::{
        scene_briefing::SceneBriefing, scene_code_entry::SceneCodeEntry,
        scene_debrief::SceneDebrief, scene_level::SceneLevel, scene_main_screen::SceneMainScreen,
    },
    state::{self, GameState},
    timing::RenderConfiguration,
};

pub fn create_scene<'a, T>(
    game_data: Rc<GameData>,
    game_state: GameState,
    render_configuration: &RenderConfiguration,
    audio_engine: &'a mut AudioEngine,
    canvas: &mut Canvas<Window>,
    texture_creator: &'a TextureCreator<T>,
) -> Result<Box<dyn Scene<'a> + 'a>> {
    match game_state.scene {
        state::Scene::Level(state) => Ok(Box::new(SceneLevel::new(
            game_data,
            game_state.global,
            state,
            render_configuration,
            audio_engine,
            texture_creator,
        )?)),
        state::Scene::Briefing(state) => Ok(Box::new(SceneBriefing::new(
            game_data,
            game_state.global,
            state,
            render_configuration,
            canvas,
            texture_creator,
        )?)),
        state::Scene::Debrief(state) => Ok(Box::new(SceneDebrief::new(
            game_data,
            game_state.global,
            state,
            canvas,
            texture_creator,
        )?)),
        state::Scene::MainScreen(state) => Ok(Box::new(SceneMainScreen::new(
            game_data,
            game_state.global,
            state,
            render_configuration,
            canvas,
            texture_creator,
        )?)),
        state::Scene::CodeEntry(state) => Ok(Box::new(SceneCodeEntry::new(
            game_data,
            game_state.global,
            state,
            texture_creator,
        )?)),
    }
}
