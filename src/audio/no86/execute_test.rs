use std::collections::BTreeMap;

use crate::audio::no86::{
    FLAG_A, FLAG_C, FLAG_D, FLAG_O, FLAG_P, FLAG_POS_C, FLAG_POS_S, FLAG_POS_Z, FLAG_S, FLAG_Z,
    GReg, IReg, SReg, State86,
    addressing_mode::{AddressingMode, BaseReg},
    bus::Bus,
    execute::{
        add8, add16, and, call, cmp8, cmp16, dec8, dec16, in_op, inc8, inc16, jcxz, jge, jmp, jmpa,
        jnx, jx, lea, lods, loop_op, mov, nop, or, out, pop, push, ret, ror, sar8, sar16, sub8,
        sub16, xor,
    },
};

struct BusFixture {
    mem: BTreeMap<(u16, u16), u8>,
    io: BTreeMap<u16, u8>,
}

impl BusFixture {
    pub fn new() -> Self {
        Self {
            mem: Default::default(),
            io: Default::default(),
        }
    }

    pub fn with_mem_8(mut self, seg: u16, addr: u16, val: u8) -> Self {
        self.mem.insert((seg, addr), val);
        self
    }

    pub fn with_mem_16(mut self, seg: u16, addr: u16, val: u16) -> Self {
        self.mem.insert((seg, addr), val as u8);
        self.mem
            .insert((seg, addr.wrapping_add(1)), (val >> 8) as u8);
        self
    }

    pub fn with_io(mut self, port: u16, val: u8) -> Self {
        self.io.insert(port, val);
        self
    }

    pub fn mem8_at(&self, seg: u16, addr: u16) -> Option<u8> {
        self.mem.get(&(seg, addr)).copied()
    }

    pub fn mem16_at(&self, seg: u16, addr: u16) -> Option<u16> {
        let msb = *self.mem.get(&(seg, addr.wrapping_add(1)))?;
        let lsb = *self.mem.get(&(seg, addr))?;

        Some((lsb as u16) | ((msb as u16) << 8))
    }

    pub fn io_at(&self, port: u16) -> Option<u8> {
        self.io.get(&port).copied()
    }
}

impl Bus for BusFixture {
    fn load8(&mut self, seg: u16, addr: u16) -> u8 {
        self.mem8_at(seg, addr).unwrap()
    }

    fn load16(&mut self, seg: u16, addr: u16) -> u16 {
        self.mem16_at(seg, addr).unwrap()
    }

    fn store8(&mut self, seg: u16, addr: u16, val: u8) {
        self.mem.insert((seg, addr), val);
    }

    fn store16(&mut self, seg: u16, addr: u16, val: u16) {
        self.store8(seg, addr, val as u8);
        self.store8(seg, addr.wrapping_add(1), (val >> 8) as u8);
    }

    fn io_load8(&mut self, port: u16) -> u8 {
        self.io_at(port).unwrap()
    }

    fn io_load16(&mut self, port: u16) -> u16 {
        let lsb = self.io_at(port).unwrap();
        let msb = self.io_at(port.wrapping_add(1)).unwrap();

        (lsb as u16) | ((msb as u16) << 8)
    }

    fn io_store8(&mut self, port: u16, val: u8) {
        self.io.insert(port, val);
    }

    fn io_store16(&mut self, port: u16, val: u16) {
        self.io_store8(port, val as u8);
        self.io_store8(port.wrapping_add(1), (val >> 8) as u8);
    }
}

type OpFn = fn(&AddressingMode, &AddressingMode, &mut State86, &mut BusFixture);

const FLAGS_ARITHMETIC: u16 = FLAG_C | FLAG_P | FLAG_A | FLAG_Z | FLAG_S | FLAG_O;

fn run8(op: OpFn, op1: u8, op2: u8, flags: u16) -> (u8, u16) {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Ax, 0xa500 | op1 as u16);
    state.flags = flags;

    op(
        &AddressingMode::GRegLsb(GReg::Ax),
        &AddressingMode::Immediate { val: op2 as u16 },
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg_msb(GReg::Ax), 0xa5);
    (state.get_greg_lsb(GReg::Ax), state.flags)
}

fn run16(op: OpFn, op1: u16, op2: u16, flags: u16) -> (u16, u16) {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Ax, op1);
    state.set_greg(GReg::Bx, op2);
    state.flags = flags;

    op(
        &AddressingMode::GReg(GReg::Ax),
        &AddressingMode::GReg(GReg::Bx),
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg(GReg::Bx), op2);
    (state.get_greg(GReg::Ax), state.flags)
}

fn run16_imm(op: OpFn, op1: u16, op2: u8, flags: u16) -> (u16, u16) {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Ax, op1);
    state.flags = flags;

    op(
        &AddressingMode::GReg(GReg::Ax),
        &AddressingMode::Immediate { val: op2 as u16 },
        &mut state,
        &mut bus,
    );

    (state.get_greg(GReg::Ax), state.flags)
}

fn run_unary8(op: OpFn, op1: u8, flags: u16) -> (u8, u16) {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Bx, ((op1 as u16) << 8) | 0x5a);
    state.flags = flags;

    op(
        &AddressingMode::GRegMsb(GReg::Bx),
        &AddressingMode::Invalid,
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg_lsb(GReg::Bx), 0x5a);
    (state.get_greg_msb(GReg::Bx), state.flags)
}

fn run_unary16(op: OpFn, op1: u16, flags: u16) -> (u16, u16) {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Cx, op1);
    state.flags = flags;

    op(
        &AddressingMode::GReg(GReg::Cx),
        &AddressingMode::Invalid,
        &mut state,
        &mut bus,
    );

    (state.get_greg(GReg::Cx), state.flags)
}

fn run_jump(op: OpFn, offset: u16, flags: u16) -> u16 {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_ireg(IReg::Ip, 0x1000);
    state.flags = flags;

    op(
        &AddressingMode::Immediate { val: offset },
        &AddressingMode::Invalid,
        &mut state,
        &mut bus,
    );

    assert_eq!(state.flags, flags);
    state.get_ireg(IReg::Ip)
}

// ---------------------------------------------------------------------------------------
// ADD
// ---------------------------------------------------------------------------------------

#[test]
fn test_add_w8_no_flags() {
    assert_eq!(run8(add8, 0x12, 0x34, 0), (0x46, 0));
}

#[test]
fn test_add_w8_carry() {
    assert_eq!(run8(add8, 0xf0, 0x20, 0), (0x10, FLAG_C));
}

#[test]
fn test_add_w8_parity() {
    assert_eq!(run8(add8, 0x01, 0x02, 0), (0x03, FLAG_P));
}

#[test]
fn test_add_w8_aux() {
    assert_eq!(run8(add8, 0x08, 0x08, 0), (0x10, FLAG_A));
}

#[test]
fn test_add_w8_zero() {
    assert_eq!(
        run8(add8, 0xff, 0x01, 0),
        (0x00, FLAG_Z | FLAG_P | FLAG_C | FLAG_A)
    );
}

#[test]
fn test_add_w8_sign() {
    assert_eq!(run8(add8, 0x80, 0x01, 0), (0x81, FLAG_S | FLAG_P));
}

#[test]
fn test_add_w8_overflow() {
    assert_eq!(run8(add8, 0x70, 0x10, 0), (0x80, FLAG_S | FLAG_O));
}

#[test]
fn test_add_w8_clears_flags() {
    assert_eq!(
        run8(add8, 0x12, 0x34, FLAGS_ARITHMETIC | FLAG_D),
        (0x46, FLAG_D)
    );
}

#[test]
fn test_add_w8_ignores_carry_in() {
    assert_eq!(run8(add8, 0x12, 0x34, FLAG_C), (0x46, 0));
}

#[test]
fn test_add_w16_no_flags() {
    assert_eq!(run16(add16, 0x1234, 0x0100, 0), (0x1334, 0));
}

#[test]
fn test_add_w16_carry() {
    assert_eq!(run16(add16, 0xf001, 0x2000, 0), (0x1001, FLAG_C));
}

#[test]
fn test_add_w16_parity() {
    assert_eq!(run16(add16, 0x0001, 0x0002, 0), (0x0003, FLAG_P));
}

#[test]
fn test_add_w16_parity_low_byte_only() {
    // parity is only computed on the low byte
    assert_eq!(run16(add16, 0x0100, 0x0001, 0), (0x0101, 0));
}

#[test]
fn test_add_w16_aux() {
    assert_eq!(run16(add16, 0x0008, 0x0008, 0), (0x0010, FLAG_A));
}

#[test]
fn test_add_w16_zero() {
    assert_eq!(
        run16(add16, 0xffff, 0x0001, 0),
        (0x0000, FLAG_Z | FLAG_P | FLAG_C | FLAG_A)
    );
}

#[test]
fn test_add_w16_sign() {
    assert_eq!(run16(add16, 0x8000, 0x0001, 0), (0x8001, FLAG_S));
}

#[test]
fn test_add_w16_overflow() {
    assert_eq!(run16(add16, 0x7001, 0x1000, 0), (0x8001, FLAG_S | FLAG_O));
}

#[test]
fn test_add_w16_clears_flags() {
    assert_eq!(
        run16(add16, 0x1234, 0x0100, FLAGS_ARITHMETIC | FLAG_D),
        (0x1334, FLAG_D)
    );
}

#[test]
fn test_add_w16_ignores_carry_in() {
    assert_eq!(run16(add16, 0x1234, 0x0100, FLAG_C), (0x1334, 0));
}

// ---------------------------------------------------------------------------------------
// SUB
// ---------------------------------------------------------------------------------------

#[test]
fn test_sub_w8_no_flags() {
    assert_eq!(run8(sub8, 0x46, 0x12, 0), (0x34, 0));
}

#[test]
fn test_sub_w8_borrow() {
    assert_eq!(run8(sub8, 0x10, 0xa0, 0), (0x70, FLAG_C));
}

#[test]
fn test_sub_w8_parity() {
    assert_eq!(run8(sub8, 0x05, 0x02, 0), (0x03, FLAG_P));
}

#[test]
fn test_sub_w8_aux() {
    assert_eq!(run8(sub8, 0x20, 0x01, 0), (0x1f, FLAG_A));
}

#[test]
fn test_sub_w8_zero() {
    assert_eq!(run8(sub8, 0x42, 0x42, 0), (0x00, FLAG_Z | FLAG_P));
}

#[test]
fn test_sub_w8_sign() {
    assert_eq!(run8(sub8, 0x87, 0x01, 0), (0x86, FLAG_S));
}

#[test]
fn test_sub_w8_overflow() {
    assert_eq!(run8(sub8, 0x90, 0x20, 0), (0x70, FLAG_O));
}

#[test]
fn test_sub_w8_clears_flags() {
    assert_eq!(
        run8(sub8, 0x46, 0x12, FLAGS_ARITHMETIC | FLAG_D),
        (0x34, FLAG_D)
    );
}

#[test]
fn test_sub_w16_no_flags() {
    assert_eq!(run16(sub16, 0x4646, 0x1212, 0), (0x3434, 0));
}

#[test]
fn test_sub_w16_borrow() {
    assert_eq!(run16(sub16, 0x1001, 0xa000, 0), (0x7001, FLAG_C));
}

#[test]
fn test_sub_w16_parity() {
    assert_eq!(run16(sub16, 0x0005, 0x0002, 0), (0x0003, FLAG_P));
}

#[test]
fn test_sub_w16_aux() {
    assert_eq!(run16(sub16, 0x0020, 0x0001, 0), (0x001f, FLAG_A));
}

#[test]
fn test_sub_w16_zero() {
    assert_eq!(run16(sub16, 0x4242, 0x4242, 0), (0x0000, FLAG_Z | FLAG_P));
}

#[test]
fn test_sub_w16_sign() {
    assert_eq!(run16(sub16, 0x8701, 0x0100, 0), (0x8601, FLAG_S));
}

#[test]
fn test_sub_w16_overflow() {
    assert_eq!(run16(sub16, 0x9001, 0x2000, 0), (0x7001, FLAG_O));
}

#[test]
fn test_sub_w16_clears_flags() {
    assert_eq!(
        run16(sub16, 0x4646, 0x1212, FLAGS_ARITHMETIC | FLAG_D),
        (0x3434, FLAG_D)
    );
}

// ---------------------------------------------------------------------------------------
// CMP (same flags as SUB, but the destination is left untouched)
// ---------------------------------------------------------------------------------------

#[test]
fn test_cmp_w8_no_flags() {
    assert_eq!(run8(cmp8, 0x46, 0x12, 0), (0x46, 0));
}

#[test]
fn test_cmp_w8_borrow() {
    assert_eq!(run8(cmp8, 0x10, 0xa0, 0), (0x10, FLAG_C));
}

#[test]
fn test_cmp_w8_parity() {
    assert_eq!(run8(cmp8, 0x05, 0x02, 0), (0x05, FLAG_P));
}

#[test]
fn test_cmp_w8_aux() {
    assert_eq!(run8(cmp8, 0x20, 0x01, 0), (0x20, FLAG_A));
}

#[test]
fn test_cmp_w8_zero() {
    assert_eq!(run8(cmp8, 0x42, 0x42, 0), (0x42, FLAG_Z | FLAG_P));
}

#[test]
fn test_cmp_w8_sign() {
    assert_eq!(run8(cmp8, 0x87, 0x01, 0), (0x87, FLAG_S));
}

#[test]
fn test_cmp_w8_overflow() {
    assert_eq!(run8(cmp8, 0x90, 0x20, 0), (0x90, FLAG_O));
}

#[test]
fn test_cmp_w8_clears_flags() {
    assert_eq!(
        run8(cmp8, 0x46, 0x12, FLAGS_ARITHMETIC | FLAG_D),
        (0x46, FLAG_D)
    );
}

#[test]
fn test_cmp_w16_no_flags() {
    assert_eq!(run16(cmp16, 0x4646, 0x1212, 0), (0x4646, 0));
}

#[test]
fn test_cmp_w16_borrow() {
    assert_eq!(run16(cmp16, 0x1001, 0xa000, 0), (0x1001, FLAG_C));
}

#[test]
fn test_cmp_w16_parity() {
    assert_eq!(run16(cmp16, 0x0005, 0x0002, 0), (0x0005, FLAG_P));
}

#[test]
fn test_cmp_w16_aux() {
    assert_eq!(run16(cmp16, 0x0020, 0x0001, 0), (0x0020, FLAG_A));
}

#[test]
fn test_cmp_w16_zero() {
    assert_eq!(run16(cmp16, 0x4242, 0x4242, 0), (0x4242, FLAG_Z | FLAG_P));
}

#[test]
fn test_cmp_w16_sign() {
    assert_eq!(run16(cmp16, 0x8701, 0x0100, 0), (0x8701, FLAG_S));
}

#[test]
fn test_cmp_w16_overflow() {
    assert_eq!(run16(cmp16, 0x9001, 0x2000, 0), (0x9001, FLAG_O));
}

#[test]
fn test_cmp_w16_clears_flags() {
    assert_eq!(
        run16(cmp16, 0x4646, 0x1212, FLAGS_ARITHMETIC | FLAG_D),
        (0x4646, FLAG_D)
    );
}

// ---------------------------------------------------------------------------------------
// INC
// ---------------------------------------------------------------------------------------

#[test]
fn test_inc_w8_no_flags() {
    assert_eq!(run_unary8(inc8, 0x12, 0), (0x13, 0));
}

#[test]
fn test_inc_w8_parity() {
    assert_eq!(run_unary8(inc8, 0x02, 0), (0x03, FLAG_P));
}

#[test]
fn test_inc_w8_aux() {
    assert_eq!(run_unary8(inc8, 0x0f, 0), (0x10, FLAG_A));
}

#[test]
fn test_inc_w8_zero() {
    assert_eq!(run_unary8(inc8, 0xff, 0), (0x00, FLAG_Z | FLAG_P | FLAG_A));
}

#[test]
fn test_inc_w8_sign() {
    assert_eq!(run_unary8(inc8, 0x82, 0), (0x83, FLAG_S));
}

#[test]
fn test_inc_w8_overflow() {
    assert_eq!(run_unary8(inc8, 0x7f, 0), (0x80, FLAG_O | FLAG_S | FLAG_A));
}

#[test]
fn test_inc_w8_preserves_carry() {
    assert_eq!(
        run_unary8(inc8, 0x12, FLAG_C | FLAG_D),
        (0x13, FLAG_C | FLAG_D)
    );
    assert_eq!(
        run_unary8(inc8, 0xff, FLAG_C),
        (0x00, FLAG_C | FLAG_Z | FLAG_P | FLAG_A)
    );
}

#[test]
fn test_inc_w8_clears_flags() {
    assert_eq!(
        run_unary8(inc8, 0x12, FLAG_P | FLAG_A | FLAG_Z | FLAG_S | FLAG_O),
        (0x13, 0)
    );
}

#[test]
fn test_inc_w16_no_flags() {
    assert_eq!(run_unary16(inc16, 0x1212, 0), (0x1213, 0));
}

#[test]
fn test_inc_w16_parity() {
    assert_eq!(run_unary16(inc16, 0x0002, 0), (0x0003, FLAG_P));
}

#[test]
fn test_inc_w16_aux() {
    assert_eq!(run_unary16(inc16, 0x000f, 0), (0x0010, FLAG_A));
}

#[test]
fn test_inc_w16_zero() {
    assert_eq!(
        run_unary16(inc16, 0xffff, 0),
        (0x0000, FLAG_Z | FLAG_P | FLAG_A)
    );
}

#[test]
fn test_inc_w16_sign() {
    assert_eq!(run_unary16(inc16, 0x8012, 0), (0x8013, FLAG_S));
}

#[test]
fn test_inc_w16_overflow() {
    assert_eq!(
        run_unary16(inc16, 0x7fff, 0),
        (0x8000, FLAG_O | FLAG_S | FLAG_A | FLAG_P)
    );
}

#[test]
fn test_inc_w16_preserves_carry() {
    assert_eq!(
        run_unary16(inc16, 0x1212, FLAG_C | FLAG_D),
        (0x1213, FLAG_C | FLAG_D)
    );
}

#[test]
fn test_inc_w16_clears_flags() {
    assert_eq!(
        run_unary16(inc16, 0x1212, FLAG_P | FLAG_A | FLAG_Z | FLAG_S | FLAG_O),
        (0x1213, 0)
    );
}

// ---------------------------------------------------------------------------------------
// DEC
// ---------------------------------------------------------------------------------------

#[test]
fn test_dec_w8_no_flags() {
    assert_eq!(run_unary8(dec8, 0x14, 0), (0x13, 0));
}

#[test]
fn test_dec_w8_parity() {
    assert_eq!(run_unary8(dec8, 0x04, 0), (0x03, FLAG_P));
}

#[test]
fn test_dec_w8_aux() {
    assert_eq!(run_unary8(dec8, 0x20, 0), (0x1f, FLAG_A));
}

#[test]
fn test_dec_w8_zero() {
    assert_eq!(run_unary8(dec8, 0x01, 0), (0x00, FLAG_Z | FLAG_P));
}

#[test]
fn test_dec_w8_sign() {
    assert_eq!(run_unary8(dec8, 0x84, 0), (0x83, FLAG_S));
}

#[test]
fn test_dec_w8_wraparound() {
    assert_eq!(run_unary8(dec8, 0x00, 0), (0xff, FLAG_S | FLAG_P | FLAG_A));
}

#[test]
fn test_dec_w8_overflow() {
    assert_eq!(run_unary8(dec8, 0x80, 0), (0x7f, FLAG_O | FLAG_A));
}

#[test]
fn test_dec_w8_preserves_carry() {
    assert_eq!(
        run_unary8(dec8, 0x14, FLAG_C | FLAG_D),
        (0x13, FLAG_C | FLAG_D)
    );
}

#[test]
fn test_dec_w8_clears_flags() {
    assert_eq!(
        run_unary8(dec8, 0x14, FLAG_P | FLAG_A | FLAG_Z | FLAG_S | FLAG_O),
        (0x13, 0)
    );
}

#[test]
fn test_dec_w16_no_flags() {
    assert_eq!(run_unary16(dec16, 0x1214, 0), (0x1213, 0));
}

#[test]
fn test_dec_w16_parity() {
    assert_eq!(run_unary16(dec16, 0x0004, 0), (0x0003, FLAG_P));
}

#[test]
fn test_dec_w16_aux() {
    assert_eq!(run_unary16(dec16, 0x0020, 0), (0x001f, FLAG_A));
}

#[test]
fn test_dec_w16_zero() {
    assert_eq!(run_unary16(dec16, 0x0001, 0), (0x0000, FLAG_Z | FLAG_P));
}

#[test]
fn test_dec_w16_sign() {
    assert_eq!(run_unary16(dec16, 0x8014, 0), (0x8013, FLAG_S));
}

#[test]
fn test_dec_w16_wraparound() {
    assert_eq!(
        run_unary16(dec16, 0x0000, 0),
        (0xffff, FLAG_S | FLAG_P | FLAG_A)
    );
}

#[test]
fn test_dec_w16_overflow() {
    assert_eq!(
        run_unary16(dec16, 0x8000, 0),
        (0x7fff, FLAG_O | FLAG_A | FLAG_P)
    );
}

#[test]
fn test_dec_w16_preserves_carry() {
    assert_eq!(
        run_unary16(dec16, 0x1214, FLAG_C | FLAG_D),
        (0x1213, FLAG_C | FLAG_D)
    );
}

#[test]
fn test_dec_w16_clears_flags() {
    assert_eq!(
        run_unary16(dec16, 0x1214, FLAG_P | FLAG_A | FLAG_Z | FLAG_S | FLAG_O),
        (0x1213, 0)
    );
}

// ---------------------------------------------------------------------------------------
// AND
// ---------------------------------------------------------------------------------------

#[test]
fn test_and_w8_f3_7a() {
    let mut bus = BusFixture::new();

    let mut state: State86 = Default::default();
    state.set_greg_lsb(GReg::Ax, 0xf3);

    and::<BusFixture, u8>(
        &AddressingMode::GRegLsb(GReg::Ax),
        &AddressingMode::Immediate { val: 0x7a },
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg_lsb(GReg::Ax), 0x72);
    assert_eq!(state.flags, FLAG_P);
}

#[test]
fn test_and_w8_no_flags() {
    assert_eq!(run8(and::<BusFixture, u8>, 0x13, 0x37, 0), (0x13, 0));
}

#[test]
fn test_and_w8_sign() {
    assert_eq!(run8(and::<BusFixture, u8>, 0xf3, 0x83, 0), (0x83, FLAG_S));
}

#[test]
fn test_and_w8_zero() {
    assert_eq!(
        run8(and::<BusFixture, u8>, 0xf0, 0x0f, 0),
        (0x00, FLAG_Z | FLAG_P)
    );
}

#[test]
fn test_and_w8_clears_flags() {
    assert_eq!(
        run8(and::<BusFixture, u8>, 0x13, 0x37, FLAGS_ARITHMETIC | FLAG_D),
        (0x13, FLAG_D)
    );
}

#[test]
fn test_and_w16_no_flags() {
    assert_eq!(
        run16(and::<BusFixture, u16>, 0x1313, 0x3737, 0),
        (0x1313, 0)
    );
}

#[test]
fn test_and_w16_parity() {
    assert_eq!(
        run16(and::<BusFixture, u16>, 0xf3f3, 0x7a7a, 0),
        (0x7272, FLAG_P)
    );
}

#[test]
fn test_and_w16_sign() {
    assert_eq!(
        run16(and::<BusFixture, u16>, 0xf0f3, 0x8083, 0),
        (0x8083, FLAG_S)
    );
}

#[test]
fn test_and_w16_zero() {
    assert_eq!(
        run16(and::<BusFixture, u16>, 0xf00f, 0x0ff0, 0),
        (0x0000, FLAG_Z | FLAG_P)
    );
}

#[test]
fn test_and_w16_clears_flags() {
    assert_eq!(
        run16(
            and::<BusFixture, u16>,
            0x1313,
            0x3737,
            FLAGS_ARITHMETIC | FLAG_D
        ),
        (0x1313, FLAG_D)
    );
}

// ---------------------------------------------------------------------------------------
// OR
// ---------------------------------------------------------------------------------------

#[test]
fn test_or_w8_no_flags() {
    assert_eq!(run8(or::<BusFixture, u8>, 0x10, 0x03, 0), (0x13, 0));
}

#[test]
fn test_or_w8_parity() {
    assert_eq!(run8(or::<BusFixture, u8>, 0x50, 0x03, 0), (0x53, FLAG_P));
}

#[test]
fn test_or_w8_sign() {
    assert_eq!(run8(or::<BusFixture, u8>, 0x80, 0x03, 0), (0x83, FLAG_S));
}

#[test]
fn test_or_w8_zero() {
    assert_eq!(
        run8(or::<BusFixture, u8>, 0x00, 0x00, 0),
        (0x00, FLAG_Z | FLAG_P)
    );
}

#[test]
fn test_or_w8_clears_flags() {
    assert_eq!(
        run8(or::<BusFixture, u8>, 0x10, 0x03, FLAGS_ARITHMETIC | FLAG_D),
        (0x13, FLAG_D)
    );
}

#[test]
fn test_or_w16_no_flags() {
    assert_eq!(run16(or::<BusFixture, u16>, 0x1000, 0x0013, 0), (0x1013, 0));
}

#[test]
fn test_or_w16_parity() {
    assert_eq!(
        run16(or::<BusFixture, u16>, 0x5000, 0x0053, 0),
        (0x5053, FLAG_P)
    );
}

#[test]
fn test_or_w16_sign() {
    assert_eq!(
        run16(or::<BusFixture, u16>, 0x8000, 0x0083, 0),
        (0x8083, FLAG_S)
    );
}

#[test]
fn test_or_w16_zero() {
    assert_eq!(
        run16(or::<BusFixture, u16>, 0x0000, 0x0000, 0),
        (0x0000, FLAG_Z | FLAG_P)
    );
}

#[test]
fn test_or_w16_clears_flags() {
    assert_eq!(
        run16(
            or::<BusFixture, u16>,
            0x1000,
            0x0013,
            FLAGS_ARITHMETIC | FLAG_D
        ),
        (0x1013, FLAG_D)
    );
}

// ---------------------------------------------------------------------------------------
// XOR
// ---------------------------------------------------------------------------------------

#[test]
fn test_xor_w8_no_flags() {
    assert_eq!(run8(xor::<BusFixture, u8>, 0x10, 0x03, 0), (0x13, 0));
}

#[test]
fn test_xor_w8_parity() {
    assert_eq!(run8(xor::<BusFixture, u8>, 0xff, 0xac, 0), (0x53, FLAG_P));
}

#[test]
fn test_xor_w8_sign() {
    assert_eq!(run8(xor::<BusFixture, u8>, 0x03, 0x80, 0), (0x83, FLAG_S));
}

#[test]
fn test_xor_w8_zero() {
    assert_eq!(
        run8(xor::<BusFixture, u8>, 0x5a, 0x5a, 0),
        (0x00, FLAG_Z | FLAG_P)
    );
}

#[test]
fn test_xor_w8_clears_flags() {
    assert_eq!(
        run8(xor::<BusFixture, u8>, 0x10, 0x03, FLAGS_ARITHMETIC | FLAG_D),
        (0x13, FLAG_D)
    );
}

#[test]
fn test_xor_w16_no_flags() {
    assert_eq!(
        run16(xor::<BusFixture, u16>, 0x1000, 0x0013, 0),
        (0x1013, 0)
    );
}

#[test]
fn test_xor_w16_parity() {
    assert_eq!(
        run16(xor::<BusFixture, u16>, 0xffff, 0xafac, 0),
        (0x5053, FLAG_P)
    );
}

#[test]
fn test_xor_w16_sign() {
    assert_eq!(
        run16(xor::<BusFixture, u16>, 0x0003, 0x8080, 0),
        (0x8083, FLAG_S)
    );
}

#[test]
fn test_xor_w16_zero() {
    assert_eq!(
        run16(xor::<BusFixture, u16>, 0x5a5a, 0x5a5a, 0),
        (0x0000, FLAG_Z | FLAG_P)
    );
}

#[test]
fn test_xor_w16_clears_flags() {
    assert_eq!(
        run16(
            xor::<BusFixture, u16>,
            0x1000,
            0x0013,
            FLAGS_ARITHMETIC | FLAG_D
        ),
        (0x1013, FLAG_D)
    );
}

// ---------------------------------------------------------------------------------------
// SAR
// ---------------------------------------------------------------------------------------

#[test]
fn test_sar_w8_positive() {
    assert_eq!(run8(sar8, 0x34, 2, 0), (0x0d, 0));
}

#[test]
fn test_sar_w8_negative() {
    assert_eq!(run8(sar8, 0x84, 2, 0), (0xe1, FLAG_S | FLAG_P));
}

#[test]
fn test_sar_w8_carry() {
    assert_eq!(run8(sar8, 0x35, 1, 0), (0x1a, FLAG_C));
    // carry is the last bit shifted out
    assert_eq!(run8(sar8, 0x36, 2, 0), (0x0d, FLAG_C));
}

#[test]
fn test_sar_w8_parity() {
    assert_eq!(run8(sar8, 0x0c, 2, 0), (0x03, FLAG_P));
}

#[test]
fn test_sar_w8_zero() {
    assert_eq!(run8(sar8, 0x01, 1, 0), (0x00, FLAG_Z | FLAG_P | FLAG_C));
}

#[test]
fn test_sar_w8_count_exceeds_width() {
    assert_eq!(run8(sar8, 0x80, 9, 0), (0xff, FLAG_S | FLAG_P | FLAG_C));
    assert_eq!(run8(sar8, 0x7f, 8, 0), (0x00, FLAG_Z | FLAG_P));
}

#[test]
fn test_sar_w8_count_zero() {
    let flags = FLAG_C | FLAG_Z | FLAG_O;
    assert_eq!(run8(sar8, 0x34, 0, flags), (0x34, flags));
}

#[test]
fn test_sar_w8_clears_flags() {
    assert_eq!(
        run8(sar8, 0x34, 2, FLAGS_ARITHMETIC | FLAG_D),
        (0x0d, FLAG_D)
    );
}

#[test]
fn test_sar_w16_positive() {
    assert_eq!(run16_imm(sar16, 0x3434, 2, 0), (0x0d0d, 0));
}

#[test]
fn test_sar_w16_negative() {
    assert_eq!(run16_imm(sar16, 0x8484, 2, 0), (0xe121, FLAG_S | FLAG_P));
}

#[test]
fn test_sar_w16_carry() {
    assert_eq!(run16_imm(sar16, 0x0035, 1, 0), (0x001a, FLAG_C));
    // carry is the last bit shifted out
    assert_eq!(run16_imm(sar16, 0x0036, 2, 0), (0x000d, FLAG_C));
}

#[test]
fn test_sar_w16_parity() {
    assert_eq!(run16_imm(sar16, 0x000c, 2, 0), (0x0003, FLAG_P));
}

#[test]
fn test_sar_w16_zero() {
    assert_eq!(
        run16_imm(sar16, 0x0001, 1, 0),
        (0x0000, FLAG_Z | FLAG_P | FLAG_C)
    );
}

#[test]
fn test_sar_w16_count_exceeds_width() {
    assert_eq!(
        run16_imm(sar16, 0x8000, 17, 0),
        (0xffff, FLAG_S | FLAG_P | FLAG_C)
    );
    assert_eq!(run16_imm(sar16, 0x7fff, 16, 0), (0x0000, FLAG_Z | FLAG_P));
}

#[test]
fn test_sar_w16_count_zero() {
    let flags = FLAG_C | FLAG_Z | FLAG_O;
    assert_eq!(run16_imm(sar16, 0x3434, 0, flags), (0x3434, flags));
}

#[test]
fn test_sar_w16_clears_flags() {
    assert_eq!(
        run16_imm(sar16, 0x3434, 2, FLAGS_ARITHMETIC | FLAG_D),
        (0x0d0d, FLAG_D)
    );
}

// ---------------------------------------------------------------------------------------
// ROR
// ---------------------------------------------------------------------------------------

#[test]
fn test_ror_w8_no_flags() {
    assert_eq!(run8(ror::<BusFixture, u8>, 0x12, 4, 0), (0x21, 0));
}

#[test]
fn test_ror_w8_carry_and_overflow() {
    assert_eq!(
        run8(ror::<BusFixture, u8>, 0x01, 1, 0),
        (0x80, FLAG_C | FLAG_O)
    );
}

#[test]
fn test_ror_w8_overflow() {
    assert_eq!(run8(ror::<BusFixture, u8>, 0x80, 1, 0), (0x40, FLAG_O));
}

#[test]
fn test_ror_w8_carry() {
    assert_eq!(run8(ror::<BusFixture, u8>, 0x81, 1, 0), (0xc0, FLAG_C));
}

#[test]
fn test_ror_w8_clears_flags() {
    assert_eq!(
        run8(ror::<BusFixture, u8>, 0x12, 4, FLAG_C | FLAG_O),
        (0x21, 0)
    );
}

#[test]
fn test_ror_w8_preserves_other_flags() {
    let flags = FLAG_P | FLAG_A | FLAG_Z | FLAG_S | FLAG_D;
    assert_eq!(run8(ror::<BusFixture, u8>, 0x12, 4, flags), (0x21, flags));
}

#[test]
fn test_ror_w8_count_zero() {
    let flags = FLAG_C | FLAG_O;
    assert_eq!(run8(ror::<BusFixture, u8>, 0x12, 0, flags), (0x12, flags));
}

#[test]
fn test_ror_w16_no_flags() {
    assert_eq!(run16_imm(ror::<BusFixture, u16>, 0x1234, 4, 0), (0x4123, 0));
}

#[test]
fn test_ror_w16_carry_and_overflow() {
    assert_eq!(
        run16_imm(ror::<BusFixture, u16>, 0x0001, 1, 0),
        (0x8000, FLAG_C | FLAG_O)
    );
}

#[test]
fn test_ror_w16_overflow() {
    assert_eq!(
        run16_imm(ror::<BusFixture, u16>, 0x8000, 1, 0),
        (0x4000, FLAG_O)
    );
}

#[test]
fn test_ror_w16_carry() {
    assert_eq!(
        run16_imm(ror::<BusFixture, u16>, 0x8001, 1, 0),
        (0xc000, FLAG_C)
    );
}

#[test]
fn test_ror_w16_clears_flags() {
    assert_eq!(
        run16_imm(ror::<BusFixture, u16>, 0x1234, 4, FLAG_C | FLAG_O),
        (0x4123, 0)
    );
}

#[test]
fn test_ror_w16_preserves_other_flags() {
    let flags = FLAG_P | FLAG_A | FLAG_Z | FLAG_S | FLAG_D;
    assert_eq!(
        run16_imm(ror::<BusFixture, u16>, 0x1234, 4, flags),
        (0x4123, flags)
    );
}

#[test]
fn test_ror_w16_count_zero() {
    let flags = FLAG_C | FLAG_O;
    assert_eq!(
        run16_imm(ror::<BusFixture, u16>, 0x1234, 0, flags),
        (0x1234, flags)
    );
}

// ---------------------------------------------------------------------------------------
// Jumps
// ---------------------------------------------------------------------------------------

#[test]
fn test_jmp_w8() {
    assert_eq!(run_jump(jmp::<BusFixture, u8>, 0x10, 0), 0x1010);
    assert_eq!(run_jump(jmp::<BusFixture, u8>, 0xfe, 0), 0x0ffe);
}

#[test]
fn test_jmp_w16() {
    assert_eq!(run_jump(jmp::<BusFixture, u16>, 0x1234, 0), 0x2234);
    assert_eq!(run_jump(jmp::<BusFixture, u16>, 0xfffe, 0), 0x0ffe);
}

#[test]
fn test_jmp_wraparound() {
    assert_eq!(run_jump(jmp::<BusFixture, u16>, 0xf000, 0), 0x0000);
    assert_eq!(run_jump(jmp::<BusFixture, u16>, 0xf001, 0), 0x0001);
}

#[test]
fn test_jx_c_w8() {
    let op = jx::<FLAG_POS_C, BusFixture, u8>;
    assert_eq!(run_jump(op, 0xf0, FLAG_C), 0x0ff0);
    assert_eq!(run_jump(op, 0xf0, !FLAG_C), 0x1000);
}

#[test]
fn test_jx_c_w16() {
    let op = jx::<FLAG_POS_C, BusFixture, u16>;
    assert_eq!(run_jump(op, 0x0100, FLAG_C), 0x1100);
    assert_eq!(run_jump(op, 0x0100, !FLAG_C), 0x1000);
}

#[test]
fn test_jx_z_w8() {
    let op = jx::<FLAG_POS_Z, BusFixture, u8>;
    assert_eq!(run_jump(op, 0xf0, FLAG_Z), 0x0ff0);
    assert_eq!(run_jump(op, 0xf0, !FLAG_Z), 0x1000);
}

#[test]
fn test_jx_z_w16() {
    let op = jx::<FLAG_POS_Z, BusFixture, u16>;
    assert_eq!(run_jump(op, 0x0100, FLAG_Z), 0x1100);
    assert_eq!(run_jump(op, 0x0100, !FLAG_Z), 0x1000);
}

#[test]
fn test_jx_s_w8() {
    let op = jx::<FLAG_POS_S, BusFixture, u8>;
    assert_eq!(run_jump(op, 0xf0, FLAG_S), 0x0ff0);
    assert_eq!(run_jump(op, 0xf0, !FLAG_S), 0x1000);
}

#[test]
fn test_jx_s_w16() {
    let op = jx::<FLAG_POS_S, BusFixture, u16>;
    assert_eq!(run_jump(op, 0x0100, FLAG_S), 0x1100);
    assert_eq!(run_jump(op, 0x0100, !FLAG_S), 0x1000);
}

#[test]
fn test_jnx_c_w8() {
    let op = jnx::<FLAG_POS_C, BusFixture, u8>;
    assert_eq!(run_jump(op, 0xf0, !FLAG_C), 0x0ff0);
    assert_eq!(run_jump(op, 0xf0, FLAG_C), 0x1000);
}

#[test]
fn test_jnx_c_w16() {
    let op = jnx::<FLAG_POS_C, BusFixture, u16>;
    assert_eq!(run_jump(op, 0x0100, !FLAG_C), 0x1100);
    assert_eq!(run_jump(op, 0x0100, FLAG_C), 0x1000);
}

#[test]
fn test_jnx_z_w8() {
    let op = jnx::<FLAG_POS_Z, BusFixture, u8>;
    assert_eq!(run_jump(op, 0xf0, !FLAG_Z), 0x0ff0);
    assert_eq!(run_jump(op, 0xf0, FLAG_Z), 0x1000);
}

#[test]
fn test_jnx_z_w16() {
    let op = jnx::<FLAG_POS_Z, BusFixture, u16>;
    assert_eq!(run_jump(op, 0x0100, !FLAG_Z), 0x1100);
    assert_eq!(run_jump(op, 0x0100, FLAG_Z), 0x1000);
}

#[test]
fn test_jnx_s_w8() {
    let op = jnx::<FLAG_POS_S, BusFixture, u8>;
    assert_eq!(run_jump(op, 0xf0, !FLAG_S), 0x0ff0);
    assert_eq!(run_jump(op, 0xf0, FLAG_S), 0x1000);
}

#[test]
fn test_jnx_s_w16() {
    let op = jnx::<FLAG_POS_S, BusFixture, u16>;
    assert_eq!(run_jump(op, 0x0100, !FLAG_S), 0x1100);
    assert_eq!(run_jump(op, 0x0100, FLAG_S), 0x1000);
}

#[test]
fn test_jge_w8() {
    let op = jge::<BusFixture, u8>;
    assert_eq!(run_jump(op, 0xf0, 0), 0x0ff0);
    assert_eq!(run_jump(op, 0xf0, FLAG_S | FLAG_O), 0x0ff0);
    assert_eq!(run_jump(op, 0xf0, FLAG_S), 0x1000);
    assert_eq!(run_jump(op, 0xf0, FLAG_O), 0x1000);
    // other flags are irrelevant
    assert_eq!(run_jump(op, 0xf0, !(FLAG_S | FLAG_O)), 0x0ff0);
}

#[test]
fn test_jge_w16() {
    let op = jge::<BusFixture, u16>;
    assert_eq!(run_jump(op, 0x0100, 0), 0x1100);
    assert_eq!(run_jump(op, 0x0100, FLAG_S | FLAG_O), 0x1100);
    assert_eq!(run_jump(op, 0x0100, FLAG_S), 0x1000);
    assert_eq!(run_jump(op, 0x0100, FLAG_O), 0x1000);
    assert_eq!(run_jump(op, 0x0100, !(FLAG_S | FLAG_O)), 0x1100);
}

fn run_cx_jump(op: OpFn, offset: u16, cx: u16) -> (u16, u16) {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_ireg(IReg::Ip, 0x1000);
    state.set_greg(GReg::Cx, cx);

    op(
        &AddressingMode::Immediate { val: offset },
        &AddressingMode::Invalid,
        &mut state,
        &mut bus,
    );

    assert_eq!(state.flags, 0);
    (state.get_ireg(IReg::Ip), state.get_greg(GReg::Cx))
}

#[test]
fn test_jcxz_w8() {
    let op = jcxz::<BusFixture, u8>;
    assert_eq!(run_cx_jump(op, 0xf0, 0), (0x0ff0, 0));
    assert_eq!(run_cx_jump(op, 0xf0, 1), (0x1000, 1));
    assert_eq!(run_cx_jump(op, 0xf0, 0x0100), (0x1000, 0x0100));
}

#[test]
fn test_jcxz_w16() {
    let op = jcxz::<BusFixture, u16>;
    assert_eq!(run_cx_jump(op, 0x0100, 0), (0x1100, 0));
    assert_eq!(run_cx_jump(op, 0x0100, 1), (0x1000, 1));
    assert_eq!(run_cx_jump(op, 0x0100, 0x0100), (0x1000, 0x0100));
}

#[test]
fn test_loop_w8() {
    let op = loop_op::<BusFixture, u8>;
    assert_eq!(run_cx_jump(op, 0xf0, 2), (0x0ff0, 1));
    assert_eq!(run_cx_jump(op, 0xf0, 1), (0x1000, 0));
    assert_eq!(run_cx_jump(op, 0xf0, 0), (0x0ff0, 0xffff));
}

#[test]
fn test_loop_w16() {
    let op = loop_op::<BusFixture, u16>;
    assert_eq!(run_cx_jump(op, 0x0100, 2), (0x1100, 1));
    assert_eq!(run_cx_jump(op, 0x0100, 1), (0x1000, 0));
    assert_eq!(run_cx_jump(op, 0x0100, 0), (0x1100, 0xffff));
}

#[test]
fn test_jmpa() {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_ireg(IReg::Ip, 0x1000);
    state.set_greg(GReg::Ax, 0x4321);

    jmpa(
        &AddressingMode::GReg(GReg::Ax),
        &AddressingMode::Invalid,
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_ireg(IReg::Ip), 0x4321);
    assert_eq!(state.get_greg(GReg::Ax), 0x4321);
}

// ---------------------------------------------------------------------------------------
// Stack
// ---------------------------------------------------------------------------------------

#[test]
fn test_push_w16() {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_sreg(SReg::Ss, 0x1234);
    state.set_ireg(IReg::Sp, 0x5678);
    state.set_greg(GReg::Bx, 0xbeef);

    push::<BusFixture, u16>(
        &AddressingMode::GReg(GReg::Bx),
        &AddressingMode::Invalid,
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_sreg(SReg::Ss), 0x1234);
    assert_eq!(state.get_ireg(IReg::Sp), 0x5676);
    assert_eq!(bus.mem16_at(0x1234, 0x5676), Some(0xbeef));
    assert_eq!(bus.mem8_at(0x1234, 0x5676), Some(0xef));
}

#[test]
fn test_pop_w8() {
    let mut bus = BusFixture::new().with_mem_8(0x1234, 0x5677, 0x42);
    let mut state: State86 = Default::default();
    state.set_sreg(SReg::Ss, 0x1234);
    state.set_ireg(IReg::Sp, 0x5677);
    state.set_greg(GReg::Ax, 0xff00);

    pop::<BusFixture, u8>(
        &AddressingMode::GRegLsb(GReg::Ax),
        &AddressingMode::Invalid,
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg(GReg::Ax), 0xff42);
    assert_eq!(state.get_ireg(IReg::Sp), 0x5678);
}

#[test]
fn test_pop_w16() {
    let mut bus = BusFixture::new().with_mem_16(0x1234, 0x5676, 0xbeef);
    let mut state: State86 = Default::default();
    state.set_sreg(SReg::Ss, 0x1234);
    state.set_ireg(IReg::Sp, 0x5676);

    pop::<BusFixture, u16>(
        &AddressingMode::GReg(GReg::Bx),
        &AddressingMode::Invalid,
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg(GReg::Bx), 0xbeef);
    assert_eq!(state.get_ireg(IReg::Sp), 0x5678);
}

fn run_call(op: OpFn, offset: u16) -> (u16, u16, Option<u16>) {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_ireg(IReg::Ip, 0x1000);
    state.set_sreg(SReg::Ss, 0x1234);
    state.set_ireg(IReg::Sp, 0x5678);

    op(
        &AddressingMode::Immediate { val: offset },
        &AddressingMode::Invalid,
        &mut state,
        &mut bus,
    );

    (
        state.get_ireg(IReg::Ip),
        state.get_ireg(IReg::Sp),
        bus.mem16_at(0x1234, 0x5676),
    )
}

#[test]
fn test_call_w8() {
    let op = call::<BusFixture, u8>;
    assert_eq!(run_call(op, 0x10), (0x1010, 0x5676, Some(0x1000)));
    assert_eq!(run_call(op, 0xf0), (0x0ff0, 0x5676, Some(0x1000)));
}

#[test]
fn test_call_w16() {
    let op = call::<BusFixture, u16>;
    assert_eq!(run_call(op, 0x2000), (0x3000, 0x5676, Some(0x1000)));
    assert_eq!(run_call(op, 0xff00), (0x0f00, 0x5676, Some(0x1000)));
}

#[test]
fn test_ret() {
    let mut bus = BusFixture::new().with_mem_16(0x1234, 0x5676, 0xbeef);
    let mut state: State86 = Default::default();
    state.set_ireg(IReg::Ip, 0x1000);
    state.set_sreg(SReg::Ss, 0x1234);
    state.set_ireg(IReg::Sp, 0x5676);

    ret(
        &AddressingMode::Invalid,
        &AddressingMode::Invalid,
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_ireg(IReg::Ip), 0xbeef);
    assert_eq!(state.get_ireg(IReg::Sp), 0x5678);
}

// ---------------------------------------------------------------------------------------
// Data movement
// ---------------------------------------------------------------------------------------

#[test]
fn test_mov_w8_immediate() {
    let flags = FLAGS_ARITHMETIC | FLAG_D;
    assert_eq!(
        run8(mov::<BusFixture, u8>, 0x12, 0x42, flags),
        (0x42, flags)
    );
    assert_eq!(run8(mov::<BusFixture, u8>, 0x12, 0x42, 0), (0x42, 0));
}

#[test]
fn test_mov_w8_register() {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Ax, 0x1234);
    state.set_greg(GReg::Bx, 0x5678);

    mov::<BusFixture, u8>(
        &AddressingMode::GRegMsb(GReg::Bx),
        &AddressingMode::GRegLsb(GReg::Ax),
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg(GReg::Bx), 0x3478);
    assert_eq!(state.get_greg(GReg::Ax), 0x1234);
    assert_eq!(state.flags, 0);
}

#[test]
fn test_mov_w8_memory() {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_sreg(SReg::Ds, 0x2000);
    state.set_greg(GReg::Ax, 0x1234);

    mov::<BusFixture, u8>(
        &AddressingMode::Direct {
            seg: SReg::Ds,
            addr: 0x0100,
        },
        &AddressingMode::GRegLsb(GReg::Ax),
        &mut state,
        &mut bus,
    );

    assert_eq!(bus.mem8_at(0x2000, 0x0100), Some(0x34));
    assert_eq!(bus.mem8_at(0x2000, 0x0101), None);
}

#[test]
fn test_mov_w16_immediate() {
    let mut bus = BusFixture::new();
    let mut state = State86 {
        flags: FLAGS_ARITHMETIC | FLAG_D,
        ..Default::default()
    };

    mov::<BusFixture, u16>(
        &AddressingMode::GReg(GReg::Dx),
        &AddressingMode::Immediate { val: 0xbeef },
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg(GReg::Dx), 0xbeef);
    assert_eq!(state.flags, FLAGS_ARITHMETIC | FLAG_D);
}

#[test]
fn test_mov_w16_register() {
    let flags = FLAG_C | FLAG_Z;
    assert_eq!(
        run16(mov::<BusFixture, u16>, 0x1234, 0xbeef, flags),
        (0xbeef, flags)
    );
}

#[test]
fn test_mov_w16_sreg() {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Ax, 0xbeef);

    mov::<BusFixture, u16>(
        &AddressingMode::SReg(SReg::Es),
        &AddressingMode::GReg(GReg::Ax),
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_sreg(SReg::Es), 0xbeef);
}

#[test]
fn test_mov_w16_memory() {
    let mut bus = BusFixture::new().with_mem_16(0x2000, 0x0100, 0xbeef);
    let mut state: State86 = Default::default();
    state.set_sreg(SReg::Ds, 0x2000);

    mov::<BusFixture, u16>(
        &AddressingMode::GReg(GReg::Ax),
        &AddressingMode::Direct {
            seg: SReg::Ds,
            addr: 0x0100,
        },
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg(GReg::Ax), 0xbeef);
}

#[test]
fn test_lea() {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_sreg(SReg::Ds, 0x5555);
    state.set_greg(GReg::Bx, 0x1000);
    state.set_ireg(IReg::Si, 0x0200);
    state.flags = FLAG_C;

    lea(
        &AddressingMode::GReg(GReg::Dx),
        &AddressingMode::DirectIndexedBaseRel {
            seg: SReg::Ds,
            addr: 0x0034,
            index: IReg::Si,
            base: BaseReg::Bx,
        },
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg(GReg::Dx), 0x1234);
    assert_eq!(state.flags, FLAG_C);
    assert!(bus.mem.is_empty());
}

fn run_lods(op: OpFn, dest: AddressingMode, bus: &mut BusFixture, flags: u16) -> (u16, u16) {
    let mut state: State86 = Default::default();
    state.set_sreg(SReg::Ds, 0x2000);
    state.set_ireg(IReg::Si, 0x0100);
    state.set_greg(GReg::Ax, 0xaaaa);
    state.flags = flags;

    op(
        &dest,
        &AddressingMode::Indexed {
            seg: SReg::Ds,
            index: IReg::Si,
        },
        &mut state,
        bus,
    );

    assert_eq!(state.flags, flags);
    (state.get_greg(GReg::Ax), state.get_ireg(IReg::Si))
}

#[test]
fn test_lods_w8() {
    let mut bus = BusFixture::new().with_mem_8(0x2000, 0x0100, 0x42);
    let op = lods::<BusFixture, u8>;
    let dest = AddressingMode::GRegLsb(GReg::Ax);

    assert_eq!(run_lods(op, dest, &mut bus, 0), (0xaa42, 0x0101));
    assert_eq!(run_lods(op, dest, &mut bus, FLAG_D), (0xaa42, 0x00ff));
}

#[test]
fn test_lods_w16() {
    let mut bus = BusFixture::new().with_mem_16(0x2000, 0x0100, 0xbeef);
    let op = lods::<BusFixture, u16>;
    let dest = AddressingMode::GReg(GReg::Ax);

    assert_eq!(run_lods(op, dest, &mut bus, 0), (0xbeef, 0x0102));
    assert_eq!(run_lods(op, dest, &mut bus, FLAG_D), (0xbeef, 0x00fe));
}

#[test]
fn test_in_w8_immediate() {
    let mut bus = BusFixture::new().with_io(0x60, 0x42);
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Ax, 0xaaaa);

    in_op::<BusFixture, u8>(
        &AddressingMode::GRegLsb(GReg::Ax),
        &AddressingMode::Immediate { val: 0x60 },
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg(GReg::Ax), 0xaa42);
}

#[test]
fn test_in_w8_dx() {
    let mut bus = BusFixture::new().with_io(0x03f8, 0x42);
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Dx, 0x03f8);

    in_op::<BusFixture, u8>(
        &AddressingMode::GRegLsb(GReg::Ax),
        &AddressingMode::GReg(GReg::Dx),
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg_lsb(GReg::Ax), 0x42);
}

#[test]
fn test_in_w16_immediate() {
    let mut bus = BusFixture::new().with_io(0x60, 0xef).with_io(0x61, 0xbe);
    let mut state: State86 = Default::default();

    in_op::<BusFixture, u16>(
        &AddressingMode::GReg(GReg::Ax),
        &AddressingMode::Immediate { val: 0x60 },
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg(GReg::Ax), 0xbeef);
}

#[test]
fn test_in_w16_dx() {
    let mut bus = BusFixture::new()
        .with_io(0x03f8, 0xef)
        .with_io(0x03f9, 0xbe);
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Dx, 0x03f8);

    in_op::<BusFixture, u16>(
        &AddressingMode::GReg(GReg::Ax),
        &AddressingMode::GReg(GReg::Dx),
        &mut state,
        &mut bus,
    );

    assert_eq!(state.get_greg(GReg::Ax), 0xbeef);
}

#[test]
fn test_out_w8_immediate() {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Ax, 0xaa42);

    out::<BusFixture, u8>(
        &AddressingMode::Immediate { val: 0x60 },
        &AddressingMode::GRegLsb(GReg::Ax),
        &mut state,
        &mut bus,
    );

    assert_eq!(bus.io_at(0x60), Some(0x42));
    assert_eq!(bus.io_at(0x61), None);
}

#[test]
fn test_out_w8_dx() {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Ax, 0xaa42);
    state.set_greg(GReg::Dx, 0x03f8);

    out::<BusFixture, u8>(
        &AddressingMode::GReg(GReg::Dx),
        &AddressingMode::GRegLsb(GReg::Ax),
        &mut state,
        &mut bus,
    );

    assert_eq!(bus.io_at(0x03f8), Some(0x42));
}

#[test]
fn test_out_w16_immediate() {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Ax, 0xbeef);

    out::<BusFixture, u16>(
        &AddressingMode::Immediate { val: 0x60 },
        &AddressingMode::GReg(GReg::Ax),
        &mut state,
        &mut bus,
    );

    assert_eq!(bus.io_at(0x60), Some(0xef));
    assert_eq!(bus.io_at(0x61), Some(0xbe));
}

#[test]
fn test_out_w16_dx() {
    let mut bus = BusFixture::new();
    let mut state: State86 = Default::default();
    state.set_greg(GReg::Ax, 0xbeef);
    state.set_greg(GReg::Dx, 0x03f8);

    out::<BusFixture, u16>(
        &AddressingMode::GReg(GReg::Dx),
        &AddressingMode::GReg(GReg::Ax),
        &mut state,
        &mut bus,
    );

    assert_eq!(bus.io_at(0x03f8), Some(0xef));
    assert_eq!(bus.io_at(0x03f9), Some(0xbe));
}

#[test]
fn test_nop() {
    let mut bus = BusFixture::new();
    let mut state = State86 {
        greg: [0x1111, 0x2222, 0x3333, 0x4444],
        ireg: [0x5555, 0x6666, 0x7777, 0x8888, 0x9999],
        sreg: [0xaaaa, 0xbbbb, 0xcccc, 0xdddd],
        flags: FLAGS_ARITHMETIC | FLAG_D,
    };

    let before = state.clone();

    nop(
        &AddressingMode::Invalid,
        &AddressingMode::Invalid,
        &mut state,
        &mut bus,
    );

    assert_eq!(state.greg, before.greg);
    assert_eq!(state.ireg, before.ireg);
    assert_eq!(state.sreg, before.sreg);
    assert_eq!(state.flags, before.flags);
    assert!(bus.mem.is_empty());
    assert!(bus.io.is_empty());
}
