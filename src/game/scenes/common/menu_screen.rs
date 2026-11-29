use anyhow::Result;
use rustlings::{
    game_data::{GameData, file::palette::MENU_SCREEN_PALETTE},
    sdl::texture_from_bitmap,
};
use sdl3::{
    pixels::Color,
    rect::Rect as SdlRect,
    render::{Canvas, RenderTarget, TextureCreator},
};

pub fn draw_background<T, U: RenderTarget>(
    y: u32,
    game_data: &GameData,
    texture_creator: &TextureCreator<T>,
    canvas: &mut Canvas<U>,
) -> Result<()> {
    let bg_width = game_data.screen_background.width;
    let bh_height = game_data.screen_background.height;

    let texture_background = texture_from_bitmap(
        &game_data.screen_background,
        &MENU_SCREEN_PALETTE,
        texture_creator,
        sdl3::render::TextureAccess::Static,
    )?;

    canvas.set_draw_color(Color::RGBA(0, 0, 0, 255));
    canvas.set_blend_mode(sdl3::render::BlendMode::None);
    canvas.clear();

    let (width, height) = canvas.output_size()?;

    let mut y = y as i32;
    while y < height as i32 {
        let mut x = 0;
        while x < width as i32 {
            canvas.copy(
                &texture_background,
                None,
                SdlRect::new(x, y, bg_width, bh_height),
            )?;

            x += bg_width as i32;
        }

        y += bh_height as i32;
    }

    Ok(())
}
