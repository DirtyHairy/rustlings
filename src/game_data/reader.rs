use std::path::Path;
use std::thread::{self, ScopedJoinHandle};

use anyhow::Result;

use crate::game_data::file::adlib::read_adlib;
use crate::game_data::file::ground::read_ground;
use crate::game_data::file::level::{Level, read_level_file, read_oddtable};
use crate::game_data::file::main::read_main;
use crate::game_data::file::vgagr::read_vgagr;
use crate::game_data::file::vgaspec::read_vgaspec;
use crate::game_data::{Cursors, GameData, Image, TileSet};
use crate::game_data::{SkillPanel, load_particle_sets};

const NUM_LEVELS_FILES: usize = 10;
const LEVELS_PER_FILE: usize = 8;
const NUM_TILESETS: usize = 5;
const NUM_SPECIAL_BACKGROUND: usize = 4;

pub fn read_game_data(path: &Path) -> Result<GameData> {
    thread::scope(|s| {
        let tileset_handles: Vec<ScopedJoinHandle<Result<TileSet>>> = (0..NUM_TILESETS)
            .map(|i| {
                s.spawn(move || -> Result<TileSet> {
                    let ground_dat = read_ground(path, i)?;
                    let vgagr =
                        read_vgagr(path, i, &ground_dat.object_info, &ground_dat.terrain_info)?;

                    Ok(TileSet {
                        object_info: ground_dat.object_info,
                        terrain_info: ground_dat.terrain_info,
                        palettes: ground_dat.palettes,
                        object_sprites: vgagr.object_sprites,
                        tiles: vgagr.tiles,
                    })
                })
            })
            .collect();

        let special_background_handles: Vec<ScopedJoinHandle<Result<Image>>> = (0
            ..NUM_SPECIAL_BACKGROUND)
            .map(|i| {
                s.spawn(move || -> Result<Image> {
                    let vgaspec = read_vgaspec(path, i)?;

                    Ok(Image {
                        palette: vgaspec.palette,
                        bitmap: vgaspec.bitmap,
                    })
                })
            })
            .collect();

        let main_handle = s.spawn(|| read_main(path));

        let levels: Vec<Level> = (0..NUM_LEVELS_FILES).try_fold::<_, _, Result<Vec<Level>>>(
            Vec::with_capacity(LEVELS_PER_FILE * NUM_LEVELS_FILES),
            |mut acc, i| {
                acc.append(&mut read_level_file(path, i)?);
                Ok(acc)
            },
        )?;

        let oddtable = read_oddtable(path)?;
        let adlib = read_adlib(path)?;

        let tilesets: Vec<TileSet> = tileset_handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Result<Vec<TileSet>>>()?;

        let special_backgrounds: Vec<Image> = special_background_handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Result<Vec<Image>>>()?;

        let main = main_handle.join().unwrap()?;

        Ok(GameData {
            levels,
            oddtable,
            tilesets,
            special_backgrounds,
            skill_panel: SkillPanel::new(
                main.skill_panel,
                main.font_skill_panel,
                main.font_skill_panel_skills,
            ),
            lemming_sprites: main.lemming_sprites,
            cursors: Cursors::new(),
            font_countdown: main.font_countdown,
            font_main: main.font_main,
            screen_background: main.screen_background,
            mask_sprites: main.mask_sprites,
            particle_sets: load_particle_sets(),
            main_menu: main.main_menu,
            sound_image_adlib: adlib.sound_image,
        })
    })
}
