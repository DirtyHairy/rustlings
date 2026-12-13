use std::fmt::Display;

use crate::audio::no86::register::{GReg, IReg, SReg};

pub const FLAG_POS_C: u16 = 0;
pub const FLAG_POS_P: u16 = 2;
pub const FLAG_POS_A: u16 = 4;
pub const FLAG_POS_Z: u16 = 6;
pub const FLAG_POS_S: u16 = 7;
pub const FLAG_POS_T: u16 = 8;
pub const FLAG_POS_I: u16 = 9;
pub const FLAG_POS_D: u16 = 10;
pub const FLAG_POS_O: u16 = 11;

pub const FLAG_C: u16 = 1 << FLAG_POS_C;
pub const FLAG_P: u16 = 1 << FLAG_POS_P;
pub const FLAG_A: u16 = 1 << FLAG_POS_A;
pub const FLAG_Z: u16 = 1 << FLAG_POS_Z;
pub const FLAG_S: u16 = 1 << FLAG_POS_S;
#[allow(unused)]
pub const FLAG_T: u16 = 1 << FLAG_POS_T;
#[allow(unused)]
pub const FLAG_I: u16 = 1 << FLAG_POS_I;
#[allow(unused)]
pub const FLAG_D: u16 = 1 << FLAG_POS_D;
pub const FLAG_O: u16 = 1 << FLAG_POS_O;

#[derive(Default, Clone)]
pub struct State86 {
    pub greg: [u16; 4],
    pub ireg: [u16; 5],
    pub sreg: [u16; 4],

    pub flags: u16,
}

impl State86 {
    #[inline(always)]
    pub const fn get_greg(&self, greg: GReg) -> u16 {
        self.greg[greg as usize]
    }

    #[inline(always)]
    pub const fn get_greg_msb(&self, greg: GReg) -> u8 {
        (self.greg[greg as usize] >> 8) as u8
    }

    #[inline(always)]
    pub const fn get_reg_lsb(&self, greg: GReg) -> u8 {
        self.greg[greg as usize] as u8
    }

    #[inline(always)]
    pub const fn get_ireg(&self, ireg: IReg) -> u16 {
        self.ireg[ireg as usize]
    }

    #[inline(always)]
    pub const fn get_sreg(&self, sreg: SReg) -> u16 {
        self.sreg[sreg as usize]
    }

    #[inline(always)]
    pub const fn set_greg(&mut self, greg: GReg, value: u16) {
        self.greg[greg as usize] = value;
    }

    #[inline(always)]
    pub const fn set_greg_msb(&mut self, greg: GReg, value: u8) {
        self.greg[greg as usize] &= 0x00ff;
        self.greg[greg as usize] |= (value as u16) << 8;
    }

    #[inline(always)]
    pub const fn set_greg_lsb(&mut self, greg: GReg, value: u8) {
        self.greg[greg as usize] &= 0xff00;
        self.greg[greg as usize] |= value as u16;
    }

    #[inline(always)]
    pub const fn set_ireg(&mut self, ireg: IReg, value: u16) {
        self.ireg[ireg as usize] = value;
    }

    #[inline(always)]
    pub const fn set_sreg(&mut self, sreg: SReg, value: u16) {
        self.sreg[sreg as usize] = value;
    }
}

impl Display for State86 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "AX = {:#06x}    BX = {:#06x}    CX = {:#06x}    DX = {:#06x}",
            self.get_greg(GReg::Ax),
            self.get_greg(GReg::Bx),
            self.get_greg(GReg::Cx),
            self.get_greg(GReg::Dx)
        )?;

        writeln!(
            f,
            "SP = {:#06x}    BP = {:#06x}    SI = {:#06x}    DI = {:#06x}",
            self.get_ireg(IReg::Si),
            self.get_ireg(IReg::Bp),
            self.get_ireg(IReg::Si),
            self.get_ireg(IReg::Di),
        )?;

        writeln!(
            f,
            "CS = {:#06x}    DS = {:#06x}    ES = {:#06x}    SS = {:#06x}",
            self.get_sreg(SReg::Cs),
            self.get_sreg(SReg::Ds),
            self.get_sreg(SReg::Es),
            self.get_sreg(SReg::Ss),
        )?;

        const FLAG_CHARS: &[char] = &[
            'c', '.', 'p', '.', 'a', '.', 'z', 's', 't', 'i', 'd', 'o', '.', '.', '.', '.',
        ];

        let flags: String = FLAG_CHARS
            .iter()
            .copied()
            .enumerate()
            .rev()
            .map(|(i, c)| {
                if c == '.' || self.flags & (1 << i) == 0 {
                    c
                } else {
                    c.to_ascii_uppercase()
                }
            })
            .collect();

        write!(
            f,
            "IP = {:#06x}    flags = {}",
            self.get_ireg(IReg::Ip),
            flags
        )?;

        Ok(())
    }
}
