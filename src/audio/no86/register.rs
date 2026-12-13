#[derive(Clone, Copy)]
pub enum GReg {
    Ax = 0,
    Bx = 1,
    Cx = 2,
    Dx = 3,
}

#[derive(Clone, Copy)]
pub enum IReg {
    Sp = 0,
    Bp = 1,
    Si = 2,
    Di = 3,
    Ip = 4,
}

#[derive(Clone, Copy)]
pub enum SReg {
    Cs = 0,
    Ds = 1,
    Es = 2,
    Ss = 3,
}

impl GReg {
    pub fn disassemble_msb(self) -> &'static str {
        match self {
            Self::Ax => "AH",
            Self::Bx => "BH",
            Self::Cx => "CH",
            Self::Dx => "DH",
        }
    }

    pub fn disassemble_lsb(self) -> &'static str {
        match self {
            Self::Ax => "AL",
            Self::Bx => "BL",
            Self::Cx => "CL",
            Self::Dx => "DL",
        }
    }

    pub fn disassemble(self) -> &'static str {
        match self {
            Self::Ax => "AX",
            Self::Bx => "BX",
            Self::Cx => "CX",
            Self::Dx => "DX",
        }
    }
}

impl IReg {
    pub fn disassemble(self) -> &'static str {
        match self {
            Self::Bp => "BP",
            Self::Di => "DI",
            Self::Ip => "IP",
            Self::Si => "SI",
            Self::Sp => "SP",
        }
    }
}

impl SReg {
    pub fn disassemble(self) -> &'static str {
        match self {
            Self::Cs => "CS",
            SReg::Ds => "DS",
            SReg::Es => "ES",
            SReg::Ss => "SS",
        }
    }
}
