use num_traits::PrimInt;

use crate::audio::no86::{
    addressing_mode::AddressingMode,
    bus::Bus,
    register::{GReg, IReg, SReg},
    state::{
        FLAG_A, FLAG_C, FLAG_O, FLAG_P, FLAG_POS_A, FLAG_POS_O, FLAG_POS_P, FLAG_POS_S, FLAG_S,
        FLAG_Z, State86,
    },
};

const FLAGS_ARITHMETIC: u16 = FLAG_C | FLAG_P | FLAG_A | FLAG_S | FLAG_O | FLAG_Z;

pub trait LoadStoreTarget<B: Bus> {
    fn load(mode: &AddressingMode, state: &State86, bus: &B) -> Self;
    fn load_signed(mode: &AddressingMode, state: &State86, bus: &B) -> i16;

    fn store(&self, mode: &AddressingMode, state: &mut State86, bus: &mut B);

    fn push(&self, state: &mut State86, bus: &mut B);
    fn pop(state: &mut State86, bus: &mut B) -> Self;

    fn io_load(port: u16, bus: &B) -> Self;
    fn io_store(&self, port: u16, bus: &mut B);
}

impl<B: Bus> LoadStoreTarget<B> for u8 {
    fn load(mode: &AddressingMode, state: &State86, bus: &B) -> Self {
        mode.load8(state, bus)
    }

    fn load_signed(mode: &AddressingMode, state: &State86, bus: &B) -> i16 {
        Self::load(mode, state, bus) as i8 as i16
    }

    fn store(&self, mode: &AddressingMode, state: &mut State86, bus: &mut B) {
        mode.store8(state, bus, *self);
    }

    fn push(&self, state: &mut State86, bus: &mut B) {
        state.set_ireg(IReg::Sp, state.get_ireg(IReg::Sp).wrapping_sub(1));
        bus.store8(state.get_sreg(SReg::Ss), state.get_ireg(IReg::Sp), *self);
    }

    fn pop(state: &mut State86, bus: &mut B) -> Self {
        let val = bus.load8(state.get_sreg(SReg::Ss), state.get_ireg(IReg::Sp));
        state.set_ireg(IReg::Sp, state.get_ireg(IReg::Sp).wrapping_add(1));

        val
    }

    fn io_load(port: u16, bus: &B) -> Self {
        bus.io_load8(port)
    }

    fn io_store(&self, port: u16, bus: &mut B) {
        bus.io_store8(port, *self);
    }
}

impl<B: Bus> LoadStoreTarget<B> for u16 {
    fn load(mode: &AddressingMode, state: &State86, bus: &B) -> Self {
        mode.load16(state, bus)
    }

    fn load_signed(mode: &AddressingMode, state: &State86, bus: &B) -> i16 {
        Self::load(mode, state, bus) as i16
    }

    fn store(&self, mode: &AddressingMode, state: &mut State86, bus: &mut B) {
        mode.store16(state, bus, *self);
    }

    fn push(&self, state: &mut State86, bus: &mut B) {
        state.set_ireg(IReg::Sp, state.get_ireg(IReg::Sp).wrapping_sub(2));
        bus.store16(state.get_sreg(SReg::Ss), state.get_ireg(IReg::Sp), *self);
    }

    fn pop(state: &mut State86, bus: &mut B) -> Self {
        let val = bus.load16(state.get_sreg(SReg::Ss), state.get_ireg(IReg::Sp));
        state.set_ireg(IReg::Sp, state.get_ireg(IReg::Sp).wrapping_add(2));

        val
    }

    fn io_load(port: u16, bus: &B) -> Self {
        bus.io_load16(port)
    }

    fn io_store(&self, port: u16, bus: &mut B) {
        bus.io_store16(port, *self);
    }
}

pub trait FlagTargetUnary {
    fn update_flags_psz(&self, state: &mut State86);
}

impl FlagTargetUnary for u8 {
    #[inline]
    fn update_flags_psz(&self, state: &mut State86) {
        state.flags &= !FLAGS_ARITHMETIC;

        state.flags |= (!self.count_ones() as u16 & 0x01) << FLAG_POS_P;
        state.flags |= ((*self as u16 & 0x80) >> 7) << FLAG_POS_S;

        if *self == 0 {
            state.flags |= FLAG_Z;
        }
    }
}

impl FlagTargetUnary for u16 {
    #[inline]
    fn update_flags_psz(&self, state: &mut State86) {
        state.flags &= !FLAGS_ARITHMETIC;

        state.flags |= (!(*self as u8).count_ones() as u16 & 0x01) << FLAG_POS_P;
        state.flags |= ((*self & 0x8000) >> 15) << FLAG_POS_S;

        if *self == 0 {
            state.flags |= FLAG_Z;
        }
    }
}

pub fn and<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let op1 = T::load(mode1, state, bus);
    let op2 = T::load(mode2, state, bus);

    let res = op1 & op2;

    res.update_flags_psz(state);
    res.store(mode1, state, bus);
}

pub fn call<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let offset = T::load_signed(mode1, state, bus);

    let ip = state.get_ireg(IReg::Ip);
    ip.push(state, bus);

    state.set_ireg(IReg::Ip, ip.wrapping_add_signed(offset));
}

pub fn dec8<B: Bus>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let op = u8::load(mode1, state, bus);
    let res = op.wrapping_sub(1);
    res.store(mode1, state, bus);

    u8::update_flags_psz(&res, state);

    state.flags |= ((((op ^ res) & 0x10) >> 4) as u16) << FLAG_POS_A;
    state.flags |= (((op & (op ^ res) & 0x80) >> 7) as u16) << FLAG_POS_O;
}

pub fn dec16<B: Bus>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let op = u16::load(mode1, state, bus);
    let res = op.wrapping_sub(1);
    res.store(mode1, state, bus);

    u16::update_flags_psz(&res, state);

    state.flags |= (((op ^ res) & 0x10) >> 4) << FLAG_POS_A;
    state.flags |= ((op & (op ^ res) & 0x8000) >> 15) << FLAG_POS_O;
}

pub fn op_in<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let port = u16::load(mode2, state, bus);
    T::io_load(port, bus).store(mode1, state, bus);
}

pub fn inc8<B: Bus>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let op = u8::load(mode1, state, bus);
    let res = op.wrapping_add(1);
    res.store(mode1, state, bus);

    u8::update_flags_psz(&res, state);

    state.flags |= ((((op ^ res) & 0x10) >> 4) as u16) << FLAG_POS_A;
    state.flags |= (((!op & (op ^ res) & 0x80) >> 7) as u16) << FLAG_POS_O;
}

pub fn inc16<B: Bus>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let op = u16::load(mode1, state, bus);
    let res = op.wrapping_add(1);
    res.store(mode1, state, bus);

    u16::update_flags_psz(&res, state);

    state.flags |= (((op ^ res) & 0x10) >> 4) << FLAG_POS_A;
    state.flags |= ((!op & (op ^ res) & 0x8000) >> 15) << FLAG_POS_O;
}

#[inline]
pub fn jmp<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let offset = T::load_signed(mode1, state, bus);

    let ip = state.get_ireg(IReg::Ip);
    state.set_ireg(IReg::Ip, ip.wrapping_add_signed(offset));
}

pub fn jnz<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    if state.flags & FLAG_Z == 0 {
        jmp::<B, T>(mode1, mode2, state, bus);
    }
}

pub fn jz<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    if state.flags & FLAG_Z != 0 {
        jmp::<B, T>(mode1, mode2, state, bus);
    }
}

pub fn op_loop<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let cx = state.get_greg(GReg::Cx).wrapping_sub(1);
    state.set_greg(GReg::Cx, cx);

    if cx == 0 {
        return;
    }

    jmp::<B, T>(mode1, mode2, state, bus);
}

pub fn nop<B: Bus>(
    _mode1: &AddressingMode,
    _mode2: &AddressingMode,
    _state: &mut State86,
    _bus: &mut B,
) {
}

pub fn pop<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    T::pop(state, bus).store(mode1, state, bus);
}

pub fn push<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    T::load(mode1, state, bus).push(state, bus);
}

pub fn mov<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    T::load(mode2, state, bus).store(mode1, state, bus);
}

pub fn out<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    T::load(mode2, state, bus).io_store(u16::load(mode1, state, bus), bus);
}

pub fn ret<B: Bus>(
    _mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let ip = u16::pop(state, bus);
    state.set_ireg(IReg::Ip, ip);
}
