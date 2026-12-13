use num_traits::PrimInt;

use crate::audio::no86::{
    addressing_mode::AddressingMode,
    bus::Bus,
    register::IReg,
    state::{FLAG_A, FLAG_C, FLAG_O, FLAG_P, FLAG_POS_P, FLAG_POS_S, FLAG_S, FLAG_Z, State86},
};

const FLAGS_ARITHMETIC: u16 = FLAG_C | FLAG_P | FLAG_A | FLAG_S | FLAG_O | FLAG_Z;

pub trait LoadStoreTarget<B: Bus> {
    fn load(mode: &AddressingMode, state: &State86, bus: &B) -> Self;
    fn load_signed(mode: &AddressingMode, state: &State86, bus: &B) -> i16;

    fn store(&self, mode: &AddressingMode, state: &mut State86, bus: &mut B);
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
}

pub trait FlagTargetUnary {
    fn update_flags(&self, state: &mut State86);
}

impl FlagTargetUnary for u8 {
    fn update_flags(&self, state: &mut State86) {
        state.flags &= !FLAGS_ARITHMETIC;

        state.flags |= (!self.count_ones() as u16 & 0x01) << FLAG_POS_P;
        state.flags |= ((*self as u16 & 0x80) >> 7) << FLAG_POS_S;

        if *self == 0 {
            state.flags |= FLAG_Z;
        }
    }
}

impl FlagTargetUnary for u16 {
    fn update_flags(&self, state: &mut State86) {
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

    res.update_flags(state);
    res.store(mode1, state, bus);
}

pub fn jnz<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    if state.flags & FLAG_Z == 0 {
        let offset = T::load_signed(mode1, state, bus);

        let ip = state.get_ireg(IReg::Ip);
        state.set_ireg(IReg::Ip, ip.wrapping_add_signed(offset));
    }
}
