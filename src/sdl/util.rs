use anyhow::{Result, anyhow};
use sdl3::{
    pixels::{Color, PixelFormat},
    sys::{
        mouse::{SDL_HideCursor, SDL_SetCursor},
        timer::SDL_DelayPrecise,
    },
};

use crate::game_data::{Bitmap, PaletteEntry};

fn recast_buffer_u32(data: &mut [u8]) -> Result<&mut [u32]> {
    unsafe {
        let (prefix, res, _) = data.align_to_mut::<u32>();

        if !prefix.is_empty() {
            Err(anyhow!("misaligned texture data"))
        } else {
            Ok(res)
        }
    }
}

pub fn copy_bitmap_to_texture_data<T: Fn(Color) -> Color>(
    bitmap: &Bitmap,
    palette: &[PaletteEntry],
    texture_data: &mut [u8],
    mapping: T,
) -> Result<()> {
    let data32 = recast_buffer_u32(texture_data)?;
    let pixel_count = bitmap.width as usize * bitmap.height as usize;

    for i in 0..pixel_count {
        data32[i] = if bitmap.transparency[i] {
            0
        } else {
            let (r, g, b) = palette[bitmap.data[i] as usize];
            mapping(Color::RGBA(r, g, b, 0xff)).to_u32(&PixelFormat::RGBA8888)
        };
    }

    Ok(())
}

pub fn copy_bitmap_to_texture_data_at(
    bitmap: &Bitmap,
    palette: &[PaletteEntry],
    x: u32,
    y: u32,
    texture_data: &mut [u8],
    pitch: usize,
) -> Result<()> {
    let data32 = recast_buffer_u32(texture_data)?;

    let delta = (pitch >> 2)
        .checked_sub(bitmap.width as usize)
        .ok_or_else(|| anyhow!("invalid pitch for bitmap width"))?;

    let mut i_data = y as usize * (pitch >> 2) + x as usize;
    let mut i_bitmap = 0;
    for _ in 0..bitmap.height {
        for _ in 0..bitmap.width {
            data32[i_data] = if bitmap.transparency[i_bitmap] {
                0
            } else {
                let (r, g, b) = palette[bitmap.data[i_bitmap] as usize];
                Color::RGBA(r, g, b, 0xff).to_u32(&PixelFormat::RGBA8888)
            };

            i_data += 1;
            i_bitmap += 1;
        }

        i_data += delta;
    }

    Ok(())
}

pub fn delay_precise(nanos: u64) {
    unsafe {
        SDL_DelayPrecise(nanos);
    }
}

pub fn force_hide_cursor() {
    unsafe {
        SDL_HideCursor();
        SDL_SetCursor(std::ptr::null_mut());
    }
}
