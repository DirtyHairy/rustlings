use std::fmt::Display;

pub const FLAG_C: u16 = 1 << 0;
pub const FLAG_P: u16 = 1 << 2;
pub const FLAG_A: u16 = 1 << 4;
pub const FLAG_Z: u16 = 1 << 6;
pub const FLAG_S: u16 = 1 << 7;
pub const FLAG_T: u16 = 1 << 8;
pub const FLAG_I: u16 = 1 << 9;
pub const FLAG_D: u16 = 1 << 10;
pub const FLAG_O: u16 = 1 << 11;

#[derive(Default, Clone)]
pub struct State86 {
    pub ax: u16,
    pub bx: u16,
    pub cx: u16,
    pub dx: u16,

    pub sp: u16,
    pub bp: u16,
    pub si: u16,
    pub di: u16,

    pub cs: u16,
    pub ds: u16,
    pub es: u16,
    pub ss: u16,

    pub pc: u16,

    pub flags: u16,
}

impl Display for State86 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "AX = {:#06x}    BX = {:#06x}    CX = {:#06x}    DX = {:#06x}",
            self.ax, self.bx, self.cx, self.dx
        )?;

        writeln!(
            f,
            "SP = {:#06x}    BP = {:#06x}    SI = {:#06x}    DI = {:#06x}",
            self.sp, self.bp, self.si, self.di
        )?;

        writeln!(
            f,
            "CS = {:#06x}    DS = {:#06x}    ES = {:#06x}    SS = {:#06x}",
            self.cs, self.ds, self.es, self.ss
        )?;

        const FLAG_CHARS: &[char] = &[
            'c', '_', 'p', '_', 'a', '_', 'z', 's', 't', 'i', 'd', 'o', '_', '_', '_', '_',
        ];

        let flags: String = FLAG_CHARS
            .iter()
            .copied()
            .enumerate()
            .rev()
            .map(|(i, c)| {
                if self.flags & (1 << i) == 0 {
                    c
                } else {
                    c.to_ascii_uppercase()
                }
            })
            .collect();

        write!(f, "PC = {:#06x}    flags = {}", self.pc, flags)?;

        Ok(())
    }
}
