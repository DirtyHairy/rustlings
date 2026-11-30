use anyhow::Result;
use rustlings::{
    game_data::{GameData, file::palette::MENU_SCREEN_PALETTE},
    sdl::texture_from_bitmap,
};
use sdl3::{
    pixels::Color,
    rect::Rect as SdlRect,
    render::{Canvas, RenderTarget, Texture, TextureCreator},
};

pub struct BackgroundRenderer<'texture_creator> {
    texture_background: Texture<'texture_creator>,
}

impl<'texture_creator> BackgroundRenderer<'texture_creator> {
    pub fn new<T>(
        game_data: &GameData,
        texture_creator: &'texture_creator TextureCreator<T>,
    ) -> Result<Self> {
        let texture_background = texture_from_bitmap(
            &game_data.screen_background,
            &MENU_SCREEN_PALETTE,
            texture_creator,
            sdl3::render::TextureAccess::Static,
        )?;

        Ok(Self { texture_background })
    }

    pub fn render<T: RenderTarget>(&self, y: u32, canvas: &mut Canvas<T>) -> Result<()> {
        let bg_width = self.texture_background.width();
        let bh_height = self.texture_background.height();

        canvas.set_draw_color(Color::RGBA(0, 0, 0, 255));
        canvas.set_blend_mode(sdl3::render::BlendMode::None);
        canvas.clear();

        let (width, height) = canvas.output_size()?;

        let mut y = y as i32;
        while y < height as i32 {
            let mut x = 0;
            while x < width as i32 {
                canvas.copy(
                    &self.texture_background,
                    None,
                    SdlRect::new(x, y, bg_width, bh_height),
                )?;

                x += bg_width as i32;
            }

            y += bh_height as i32;
        }

        Ok(())
    }
}

pub fn draw_background<T, U: RenderTarget>(
    y: u32,
    game_data: &GameData,
    texture_creator: &TextureCreator<T>,
    canvas: &mut Canvas<U>,
) -> Result<()> {
    let renderer = BackgroundRenderer::new(game_data, texture_creator)?;

    renderer.render(y, canvas)
}
