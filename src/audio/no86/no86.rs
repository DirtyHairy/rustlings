use std::io::Write;

use anyhow::{Result, bail};

use crate::audio::no86::state::State86;

const RAM_SIZE: usize = 1 << 16;
const RELOCATE_SEGMENT: u16 = 0x8000;

pub struct Emulator {
    ram: Vec<u8>,
}

impl Emulator {
    pub fn new(data: &[u8]) -> Result<Self> {
        if data.len() > RAM_SIZE {
            bail!("data size exceeds RAM size: {} > {}", data.len(), RAM_SIZE);
        }

        let mut ram: Vec<u8> = vec![0; RAM_SIZE];
        ram.write_all(data)?;

        Ok(Self { ram })
    }

    pub fn run(&mut self, ah: u8, al: u8) -> Result<()> {
        let state = State86 {
            cs: RELOCATE_SEGMENT,
            ax: ((ah as u16) << 8) | (al as u16),
            ..Default::default()
        };

        println!("{}", state);

        Ok(())
    }
}
