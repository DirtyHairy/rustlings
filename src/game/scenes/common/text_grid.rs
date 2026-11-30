use anyhow::Result;
use rustlings::{
    game_data::{
        GameData,
        file::{main::resolve_main_font_index, palette::MENU_SCREEN_PALETTE},
    },
    sdl::SDLSprite,
};
use sdl3::render::{BlendMode, Canvas, RenderTarget, TextureCreator};

use crate::geometry::Rect;

pub struct TextGrid<'texture_creator> {
    width: u32,
    height: u32,
    data: Vec<u8>,

    bounds: Option<Rect>,

    font_sprite: SDLSprite<'texture_creator>,
}

impl<'texture_creator> TextGrid<'texture_creator> {
    pub fn new<T>(
        width_px: u32,
        height_px: u32,
        game_data: &GameData,
        texture_creator: &'texture_creator TextureCreator<T>,
    ) -> Result<Self> {
        let font_sprite =
            SDLSprite::from_sprite(&game_data.font_main, &MENU_SCREEN_PALETTE, texture_creator)?;

        let width = width_px / 16;
        let height = height_px / 16;

        let data: Vec<u8> = vec![255; (width * height) as usize];

        Ok(Self {
            width,
            height,
            data,
            font_sprite,

            bounds: None,
        })
    }

    pub fn write(&mut self, x: u32, y: u32, text: &str) {
        if y >= self.height {
            return;
        }

        if let Some(bounds) = &mut self.bounds {
            bounds.extend_to_include(&Rect::new(x as i32, y as i32, text.len() as u32, 1));
        } else {
            self.bounds = Some(Rect::new(x as i32, y as i32, text.len() as u32, 1));
        }

        let offset = (y * self.width) as usize;

        for (i, c) in text.chars().enumerate() {
            if x + i as u32 >= self.width {
                return;
            }

            self.data[offset + x as usize + i] = if c == ' ' {
                255
            } else {
                resolve_main_font_index(c) as u8
            };
        }
    }

    pub fn put_opaque(&mut self, x: u32, y: u32, c: char) {
        if y >= self.height || x >= self.width {
            return;
        }

        if let Some(bounds) = &mut self.bounds {
            bounds.extend_to_include(&Rect::new(x as i32, y as i32, 1, 1));
        } else {
            self.bounds = Some(Rect::new(x as i32, y as i32, 1, 1));
        }

        // Yes, I know this does not handle spaces. No, there is no code path that calls this
        // with a space. No, I do not care.
        self.data[(x + y * self.width) as usize] = resolve_main_font_index(c) as u8 | 0x80;
    }

    pub fn render<T: RenderTarget>(&mut self, canvas: &mut Canvas<T>) -> Result<()> {
        let Some(bounds) = self
            .bounds
            .and_then(|b| b.intersect(&Rect::new(0, 0, self.width, self.height)))
        else {
            return Ok(());
        };

        for y in bounds.y..bounds.y + bounds.height as i32 {
            for x in bounds.x..bounds.x + bounds.width as i32 {
                let index = self.data[(y * self.width as i32 + x) as usize];

                if index < 255 {
                    self.font_sprite
                        .texture()
                        .set_blend_mode(if index & 0x80 > 0 {
                            BlendMode::None
                        } else {
                            BlendMode::Blend
                        });

                    self.font_sprite.blit(
                        canvas,
                        x * 16,
                        y * 16,
                        (index & 0x7f) as usize,
                        1,
                        false,
                        false,
                    )?;
                }
            }
        }

        Ok(())
    }
}
