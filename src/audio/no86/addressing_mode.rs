use crate::audio::no86::{
    bus::Bus,
    register::{GReg, IReg, SReg},
    state::State86,
};

#[derive(Clone, Copy)]
pub enum BaseReg {
    Bx,
    Bp,
}

impl BaseReg {
    fn get(self, state: &State86) -> u16 {
        if matches!(self, Self::Bx) {
            state.get_greg(GReg::Bx)
        } else {
            state.get_ireg(IReg::Bp)
        }
    }

    fn disassemble(self) -> &'static str {
        match self {
            Self::Bx => "BX",
            Self::Bp => "BP",
        }
    }
}

#[derive(Clone, Copy, strum::Display)]
pub enum AddressingMode {
    Invalid,
    Immediate {
        val: u16,
    },
    Direct {
        seg: SReg,
        addr: u16,
    },
    DirectIndexed {
        seg: SReg,
        addr: u16,
        index: IReg,
    },
    Indexed {
        seg: SReg,
        index: IReg,
    },
    DirectBaseRel {
        seg: SReg,
        addr: u16,
        base: BaseReg,
    },
    DirectIndexedBaseRel {
        seg: SReg,
        addr: u16,
        index: IReg,
        base: BaseReg,
    },
    IndexedBaseRel {
        seg: SReg,
        index: IReg,
        base: BaseReg,
    },
    BaseRel {
        seg: SReg,
        base: BaseReg,
    },
    GReg(GReg),
    GRegMsb(GReg),
    GRegLsb(GReg),
    IReg(IReg),
    SReg(SReg),
}

impl AddressingMode {
    #[inline]
    pub fn address(&self, state: &State86) -> (u16, u16) {
        match *self {
            Self::Direct { seg, addr } => (state.get_sreg(seg), addr),
            Self::DirectIndexed { seg, addr, index } => (
                state.get_sreg(seg),
                addr.wrapping_add(state.get_ireg(index)),
            ),
            Self::Indexed { seg, index } => (state.get_sreg(seg), state.get_ireg(index)),
            Self::DirectBaseRel { seg, addr, base } => {
                (state.get_sreg(seg), addr.wrapping_add(base.get(state)))
            }
            Self::DirectIndexedBaseRel {
                seg,
                addr,
                index,
                base,
            } => (
                state.get_sreg(seg),
                addr.wrapping_add(state.get_ireg(index))
                    .wrapping_add(base.get(state)),
            ),
            Self::IndexedBaseRel { seg, index, base } => (
                state.get_sreg(seg),
                state.get_ireg(index).wrapping_add(base.get(state)),
            ),
            Self::BaseRel { seg, base } => (state.get_sreg(seg), base.get(state)),
            _ => unreachable!("addressing mode {} is not a memory transaction", self),
        }
    }

    pub fn load8<B: Bus>(&self, state: &State86, bus: &mut B) -> u8 {
        match self {
            &Self::GRegMsb(r) => state.get_greg_msb(r),
            &Self::GRegLsb(r) => state.get_greg_lsb(r),
            &Self::Immediate { val } => val as u8,
            Self::GReg(_) | Self::IReg(_) | Self::SReg(_) | Self::Invalid => {
                unreachable!("invalid addressing mode {} for 8 bit load", self)
            }
            _ => {
                let (seg, addr) = self.address(state);
                bus.load8(seg, addr)
            }
        }
    }

    pub fn load16<B: Bus>(&self, state: &State86, bus: &mut B) -> u16 {
        match self {
            &Self::GReg(r) => state.get_greg(r),
            &Self::IReg(r) => state.get_ireg(r),
            &Self::SReg(r) => state.get_sreg(r),
            &Self::Immediate { val } => val,
            Self::GRegMsb(_) | Self::GRegLsb(_) | Self::Invalid => {
                unreachable!("invalid addressing mode {} for 16 bit load", self)
            }
            _ => {
                let (seg, addr) = self.address(state);
                bus.load16(seg, addr)
            }
        }
    }

    pub fn store8<B: Bus>(&self, state: &mut State86, bus: &mut B, val: u8) {
        match self {
            &Self::GRegMsb(r) => state.set_greg_msb(r, val),
            &Self::GRegLsb(r) => state.set_greg_lsb(r, val),
            Self::GReg(_)
            | Self::IReg(_)
            | Self::SReg(_)
            | Self::Immediate { .. }
            | Self::Invalid => {
                unreachable!("invalid addressing mode {} for 8 bit store", self)
            }
            _ => {
                let (seg, addr) = self.address(state);
                bus.store8(seg, addr, val)
            }
        }
    }

    pub fn store16<B: Bus>(&self, state: &mut State86, bus: &mut B, val: u16) {
        match self {
            &Self::GReg(r) => state.set_greg(r, val),
            &Self::IReg(r) => state.set_ireg(r, val),
            &Self::SReg(r) => state.set_sreg(r, val),
            Self::GRegMsb(_) | Self::GRegLsb(_) | Self::Immediate { .. } | Self::Invalid => {
                unreachable!("invalid addressing mode {} for 16 bit srore", self)
            }
            _ => {
                let (seg, addr) = self.address(state);
                bus.store16(seg, addr, val)
            }
        }
    }

    pub fn disassemble(&self, prefix: Option<SReg>) -> String {
        let maybe_prefix = match prefix {
            Some(sreg) => format!("{}:", sreg.disassemble()),
            None => "".into(),
        };

        match self {
            AddressingMode::GReg(greg) => greg.disassemble().into(),
            AddressingMode::GRegMsb(greg) => greg.disassemble_msb().into(),
            AddressingMode::GRegLsb(greg) => greg.disassemble_lsb().into(),
            AddressingMode::IReg(ireg) => ireg.disassemble().into(),
            AddressingMode::SReg(sreg) => sreg.disassemble().into(),
            &AddressingMode::Immediate { val } => format!("{:#06x}", val as i16),
            &AddressingMode::Direct { addr, .. } => format!("{}[{:#06x}]", maybe_prefix, addr),
            &AddressingMode::DirectIndexed { addr, index, .. } => {
                format!(
                    "{}[{}+{:#06x}]",
                    index.disassemble(),
                    maybe_prefix,
                    addr as i16
                )
            }
            &AddressingMode::Indexed { index, .. } => {
                format!("{}[{}]", maybe_prefix, index.disassemble())
            }
            &AddressingMode::BaseRel { base, .. } => {
                format!("{}[{}]", maybe_prefix, base.disassemble())
            }
            &AddressingMode::DirectBaseRel { addr, base, .. } => {
                format!(
                    "{}[{}+{:#06x}]",
                    maybe_prefix,
                    base.disassemble(),
                    addr as i16
                )
            }
            &AddressingMode::DirectIndexedBaseRel {
                addr, index, base, ..
            } => format!(
                "{}[{}+{}+{:#06x}]",
                maybe_prefix,
                base.disassemble(),
                index.disassemble(),
                addr as i16
            ),
            &AddressingMode::IndexedBaseRel { index, base, .. } => {
                format!(
                    "{}[{}+{}]",
                    maybe_prefix,
                    base.disassemble(),
                    index.disassemble(),
                )
            }
            AddressingMode::Invalid => "".into(),
        }
    }
}
