use num_traits::{AsPrimitive, PrimInt};

use crate::audio::no86::{
    addressing_mode::AddressingMode,
    bus::Bus,
    register::{GReg, IReg, SReg},
    state::{
        FLAG_A, FLAG_C, FLAG_D, FLAG_O, FLAG_P, FLAG_POS_A, FLAG_POS_C, FLAG_POS_O, FLAG_POS_P,
        FLAG_POS_S, FLAG_S, FLAG_Z, State86,
    },
};

const FLAGS_ARITHMETIC: u16 = FLAG_C | FLAG_P | FLAG_A | FLAG_S | FLAG_O | FLAG_Z;

pub trait LoadStoreTarget<B: Bus> {
    fn load(mode: &AddressingMode, state: &State86, bus: &mut B) -> Self;
    fn load_signed(mode: &AddressingMode, state: &State86, bus: &mut B) -> i16;

    fn store(&self, mode: &AddressingMode, state: &mut State86, bus: &mut B);

    fn push(&self, state: &mut State86, bus: &mut B);
    fn pop(state: &mut State86, bus: &mut B) -> Self;

    fn io_load(port: u16, bus: &mut B) -> Self;
    fn io_store(&self, port: u16, bus: &mut B);
}

impl<B: Bus> LoadStoreTarget<B> for u8 {
    fn load(mode: &AddressingMode, state: &State86, bus: &mut B) -> Self {
        mode.load8(state, bus)
    }

    fn load_signed(mode: &AddressingMode, state: &State86, bus: &mut B) -> i16 {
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

    fn io_load(port: u16, bus: &mut B) -> Self {
        bus.io_load8(port)
    }

    fn io_store(&self, port: u16, bus: &mut B) {
        bus.io_store8(port, *self);
    }
}

impl<B: Bus> LoadStoreTarget<B> for u16 {
    fn load(mode: &AddressingMode, state: &State86, bus: &mut B) -> Self {
        mode.load16(state, bus)
    }

    fn load_signed(mode: &AddressingMode, state: &State86, bus: &mut B) -> i16 {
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

    fn io_load(port: u16, bus: &mut B) -> Self {
        bus.io_load16(port)
    }

    fn io_store(&self, port: u16, bus: &mut B) {
        bus.io_store16(port, *self);
    }
}

pub trait FlagTargetUnary {
    fn update_flags_psz(&self, state: &mut State86, clear_flags: u16);
}

impl FlagTargetUnary for u8 {
    #[inline]
    fn update_flags_psz(&self, state: &mut State86, clear_flags: u16) {
        state.flags &= !clear_flags;

        state.flags |= (!self.count_ones() as u16 & 0x01) << FLAG_POS_P;
        state.flags |= ((*self as u16 & 0x80) >> 7) << FLAG_POS_S;

        if *self == 0 {
            state.flags |= FLAG_Z;
        }
    }
}

impl FlagTargetUnary for u16 {
    #[inline]
    fn update_flags_psz(&self, state: &mut State86, clear_flags: u16) {
        state.flags &= !clear_flags;

        state.flags |= (!(*self as u8).count_ones() as u16 & 0x01) << FLAG_POS_P;
        state.flags |= ((*self & 0x8000) >> 15) << FLAG_POS_S;

        if *self == 0 {
            state.flags |= FLAG_Z;
        }
    }
}

#[inline]
fn sub8_impl<B: Bus>(
    borrow: u8,
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) -> u8 {
    let op1 = u8::load(mode1, state, bus);
    let op2 = u8::load(mode2, state, bus);

    let res16 = (op1 as u16)
        .wrapping_sub(op2 as u16)
        .wrapping_sub(borrow as u16 & 0x01);
    let res8 = res16 as u8;

    res8.update_flags_psz(state, FLAGS_ARITHMETIC);

    let cf = res16 & 0x0100;
    let of = (((op1 ^ op2) & (op1 ^ res8)) & 0x80) as u16;
    let af = ((op1 ^ op2 ^ res8) & 0x10) as u16;

    state.flags |= (cf >> 8 << FLAG_POS_C) | (of >> 7 << FLAG_POS_O) | (af >> 4 << FLAG_POS_A);

    res8
}

#[inline]
fn sub16_impl<B: Bus>(
    borrow: u8,
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) -> u16 {
    let op1 = u16::load(mode1, state, bus);
    let op2 = u16::load(mode2, state, bus);

    let res32 = (op1 as u32)
        .wrapping_sub(op2 as u32)
        .wrapping_sub(borrow as u32 & 0x01);
    let res16 = res32 as u16;

    res16.update_flags_psz(state, FLAGS_ARITHMETIC);

    let cf = res32 & 0x00010000;
    let of = ((op1 ^ op2) & (op1 ^ res16)) & 0x8000;
    let af = (op1 ^ op2 ^ res16) & 0x10;

    state.flags |=
        (((cf >> 16) as u16) << FLAG_POS_C) | (of >> 15 << FLAG_POS_O) | (af >> 4 << FLAG_POS_A);

    res16
}

#[inline]
pub fn add8_impl<B: Bus>(
    carry: u8,
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let op1 = u8::load(mode1, state, bus);
    let op2 = u8::load(mode2, state, bus);

    let res16 = (op1 as u16) + (op2 as u16) + (carry as u16 & 0x01);
    let res8 = res16 as u8;

    res8.update_flags_psz(state, FLAGS_ARITHMETIC);

    let cf = res16 & 0x0100;
    let af = ((op1 ^ op2 ^ res8) & 0x10) as u16;
    let of = ((!(op1 ^ op2) & (op1 ^ res8)) & 0x80) as u16;

    state.flags |= (cf >> 8 << FLAG_POS_C) | (af >> 4 << FLAG_POS_A) | (of >> 7 << FLAG_POS_O);

    res8.store(mode1, state, bus);
}

#[inline]
pub fn add16_impl<B: Bus>(
    carry: u8,
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let op1 = u16::load(mode1, state, bus);
    let op2 = u16::load(mode2, state, bus);

    let res32 = (op1 as u32) + (op2 as u32) + (carry as u32 & 0x01);
    let res16 = res32 as u16;

    res16.update_flags_psz(state, FLAGS_ARITHMETIC);

    let cf = res32 & 0x00010000;
    let af = (op1 ^ op2 ^ res16) & 0x10;
    let of = (!(op1 ^ op2) & (op1 ^ res16)) & 0x8000;

    state.flags |=
        (((cf >> 16) as u16) << FLAG_POS_C) | (af >> 4 << FLAG_POS_A) | (of >> 15 << FLAG_POS_O);

    res16.store(mode1, state, bus);
}

pub fn add8<B: Bus>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    add8_impl(0, mode1, mode2, state, bus);
}

pub fn add16<B: Bus>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    add16_impl(0, mode1, mode2, state, bus);
}

pub fn and<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let res = T::load(mode1, state, bus) & T::load(mode2, state, bus);

    res.update_flags_psz(state, FLAGS_ARITHMETIC);
    res.store(mode1, state, bus);
}

pub fn call<B: Bus, T: LoadStoreTarget<B> + PrimInt>(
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

pub fn cmp8<B: Bus>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    sub8_impl(0, mode1, mode2, state, bus);
}

pub fn cmp16<B: Bus>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    sub16_impl(0, mode1, mode2, state, bus);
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

    u8::update_flags_psz(&res, state, FLAGS_ARITHMETIC & !FLAG_C);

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

    u16::update_flags_psz(&res, state, FLAGS_ARITHMETIC & !FLAG_C);

    state.flags |= (((op ^ res) & 0x10) >> 4) << FLAG_POS_A;
    state.flags |= ((op & (op ^ res) & 0x8000) >> 15) << FLAG_POS_O;
}

pub fn in_op<B: Bus, T: LoadStoreTarget<B> + PrimInt>(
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

    u8::update_flags_psz(&res, state, FLAGS_ARITHMETIC & !FLAG_C);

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

    u16::update_flags_psz(&res, state, FLAGS_ARITHMETIC & !FLAG_C);

    state.flags |= (((op ^ res) & 0x10) >> 4) << FLAG_POS_A;
    state.flags |= ((!op & (op ^ res) & 0x8000) >> 15) << FLAG_POS_O;
}

pub fn jcxz<B: Bus, T: LoadStoreTarget<B> + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    if state.get_greg(GReg::Cx) == 0 {
        jmp::<B, T>(mode1, mode2, state, bus);
    }
}

pub fn jge<B: Bus, T: LoadStoreTarget<B> + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    if (state.flags & FLAG_S) >> FLAG_POS_S == (state.flags & FLAG_O) >> FLAG_POS_O {
        jmp::<B, T>(mode1, mode2, state, bus);
    }
}

#[inline]
pub fn jmp<B: Bus, T: LoadStoreTarget<B> + PrimInt>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let offset = T::load_signed(mode1, state, bus);

    let ip = state.get_ireg(IReg::Ip);
    state.set_ireg(IReg::Ip, ip.wrapping_add_signed(offset));
}

pub fn jmpa<B: Bus>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let ip = u16::load(mode1, state, bus);
    state.set_ireg(IReg::Ip, ip);
}

pub fn jnx<const FLAG_POS: u16, B: Bus, T: LoadStoreTarget<B> + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    if state.flags & (1 << FLAG_POS) == 0 {
        jmp::<B, T>(mode1, mode2, state, bus);
    }
}

pub fn jx<const FLAG_POS: u16, B: Bus, T: LoadStoreTarget<B> + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    if state.flags & (1 << FLAG_POS) != 0 {
        jmp::<B, T>(mode1, mode2, state, bus);
    }
}

pub fn lea<B: Bus>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    mode2.address(state).1.store(mode1, state, bus);
}

pub fn lods<B: Bus, T: LoadStoreTarget<B> + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let val = T::load(mode2, state, bus);

    let si = state.get_ireg(IReg::Si);
    let next_si = if state.flags & FLAG_D == 0 {
        si.wrapping_add(size_of::<T>() as u16)
    } else {
        si.wrapping_sub(size_of::<T>() as u16)
    };

    state.set_ireg(IReg::Si, next_si);

    val.store(mode1, state, bus);
}

pub fn loop_op<B: Bus, T: LoadStoreTarget<B> + PrimInt>(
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

pub fn pop<B: Bus, T: LoadStoreTarget<B> + PrimInt>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    T::pop(state, bus).store(mode1, state, bus);
}

pub fn push<B: Bus, T: LoadStoreTarget<B> + PrimInt>(
    mode1: &AddressingMode,
    _mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    T::load(mode1, state, bus).push(state, bus);
}

pub fn mov<B: Bus, T: LoadStoreTarget<B> + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    T::load(mode2, state, bus).store(mode1, state, bus);
}

pub fn out<B: Bus, T: LoadStoreTarget<B> + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    T::load(mode2, state, bus).io_store(u16::load(mode1, state, bus), bus);
}

pub fn or<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let res = T::load(mode1, state, bus) | T::load(mode2, state, bus);

    res.update_flags_psz(state, FLAGS_ARITHMETIC);
    res.store(mode1, state, bus);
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

pub fn ror<B: Bus, T: LoadStoreTarget<B> + PrimInt + AsPrimitive<u32>>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let msb_pos = size_of::<T>() * 8 - 1;

    let op2 = u8::load(mode2, state, bus);
    if op2 == 0 {
        return;
    }

    let op1 = T::load(mode1, state, bus);
    let res = op1.rotate_right(op2.as_());
    res.store(mode1, state, bus);

    state.flags &= !(FLAG_C | FLAG_O);

    let msb_new = ((res >> msb_pos).as_() & 0x01) as u16;
    let msb_old = ((op1 >> msb_pos).as_() & 0x01) as u16;

    state.flags |= msb_new << FLAG_POS_C;
    state.flags |= (msb_new ^ msb_old) << FLAG_POS_O;
}

pub fn sar8<B: Bus>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let op2 = u8::load(mode2, state, bus);
    if op2 == 0 {
        return;
    }

    let op1 = u8::load(mode1, state, bus) as i8;
    let res = (op1 >> op2.min(7)) as u8;
    res.store(mode1, state, bus);

    let cf = ((op1 >> (op2 - 1).min(7)) & 0x01) as u16;

    res.update_flags_psz(state, FLAGS_ARITHMETIC);
    state.flags |= cf << FLAG_POS_C;
}

pub fn sar16<B: Bus>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let op2 = u8::load(mode2, state, bus);
    if op2 == 0 {
        return;
    }

    let op1 = u16::load(mode1, state, bus) as i16;
    let res = (op1 >> op2.min(15)) as u16;
    res.store(mode1, state, bus);

    let cf = ((op1 >> (op2 - 1).min(15)) & 0x01) as u16;

    res.update_flags_psz(state, FLAGS_ARITHMETIC);
    state.flags |= cf << FLAG_POS_C;
}

pub fn sub8<B: Bus>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let res = sub8_impl(0, mode1, mode2, state, bus);
    res.store(mode1, state, bus);
}

pub fn sub16<B: Bus>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let res = sub16_impl(0, mode1, mode2, state, bus);
    res.store(mode1, state, bus);
}

pub fn xor<B: Bus, T: LoadStoreTarget<B> + FlagTargetUnary + PrimInt>(
    mode1: &AddressingMode,
    mode2: &AddressingMode,
    state: &mut State86,
    bus: &mut B,
) {
    let res = T::load(mode1, state, bus) ^ T::load(mode2, state, bus);

    res.update_flags_psz(state, FLAGS_ARITHMETIC);
    res.store(mode1, state, bus);
}

#[path = "./execute_test.rs"]
#[cfg(test)]
mod test;
