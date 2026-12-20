use std::path::Path;

use anyhow::{Result, bail};

use crate::game_data::file::{encoding::datfile, util::read_game_file};

pub struct Content {
    pub sound_image: Vec<u8>,
}

pub fn read_adlib(path: &Path) -> Result<Content> {
    let data = read_game_file(path, "adlib.dat")?;

    let datfile::Content { mut sections } = datfile::parse(&data)?;
    if sections.len() != 1 {
        bail!("invalid adlib.dat");
    }

    let driver = sections.remove(0).data;

    Ok(Content {
        sound_image: driver,
    })
}
