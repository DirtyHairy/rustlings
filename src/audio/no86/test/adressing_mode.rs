use crate::audio::no86::{
    GReg, IReg, SReg, State86,
    addressing_mode::{AddressingMode, BaseReg},
    test::fixture::BusFixture,
};

fn state_with_registers() -> State86 {
    let mut state: State86 = Default::default();

    state.set_greg(GReg::Ax, 0x1122);
    state.set_greg(GReg::Bx, 0x0100);
    state.set_greg(GReg::Cx, 0x3344);
    state.set_greg(GReg::Dx, 0x5566);

    state.set_ireg(IReg::Sp, 0xfffe);
    state.set_ireg(IReg::Bp, 0x0200);
    state.set_ireg(IReg::Si, 0x0030);
    state.set_ireg(IReg::Di, 0x0004);
    state.set_ireg(IReg::Ip, 0x0400);

    state.set_sreg(SReg::Ds, 0x1000);
    state.set_sreg(SReg::Es, 0x2000);
    state.set_sreg(SReg::Ss, 0x3000);
    state.set_sreg(SReg::Cs, 0x4000);

    state
}

fn assert_registers_eq(actual: &State86, expected: &State86) {
    assert_eq!(actual.greg, expected.greg);
    assert_eq!(actual.ireg, expected.ireg);
    assert_eq!(actual.sreg, expected.sreg);
    assert_eq!(actual.flags, expected.flags);
}

#[test]
fn test_immediate_read8() {
    let state: State86 = Default::default();
    let mut bus = BusFixture::new();

    assert_eq!(
        AddressingMode::Immediate { val: 0xfe42 }.load8(&state, &mut bus),
        0x42
    )
}

#[test]
fn test_immediate_read16() {
    let state: State86 = Default::default();
    let mut bus = BusFixture::new();

    assert_eq!(
        AddressingMode::Immediate { val: 0xfe42 }.load16(&state, &mut bus),
        0xfe42
    )
}

#[test]
#[should_panic = "unreachable"]
fn test_immediate_store8() {
    let mut state: State86 = Default::default();
    let mut bus = BusFixture::new();

    AddressingMode::Immediate { val: 0xfe42 }.store8(&mut state, &mut bus, 0x42);
}

#[test]
#[should_panic = "unreachable"]
fn test_immediate_store16() {
    let mut state: State86 = Default::default();
    let mut bus = BusFixture::new();

    AddressingMode::Immediate { val: 0xfe42 }.store16(&mut state, &mut bus, 0xfe42);
}

#[test]
#[should_panic = "unreachable"]
fn test_invalid_read8() {
    let state: State86 = Default::default();
    let mut bus = BusFixture::new();

    AddressingMode::Invalid.load8(&state, &mut bus);
}

#[test]
#[should_panic = "unreachable"]
fn test_invalid_read16() {
    let state: State86 = Default::default();
    let mut bus = BusFixture::new();

    AddressingMode::Invalid.load16(&state, &mut bus);
}

#[test]
#[should_panic = "unreachable"]
fn test_invalid_store8() {
    let mut state: State86 = Default::default();
    let mut bus = BusFixture::new();

    AddressingMode::Invalid.store8(&mut state, &mut bus, 0x42);
}

#[test]
#[should_panic = "unreachable"]
fn test_invalid_store16() {
    let mut state: State86 = Default::default();
    let mut bus = BusFixture::new();

    AddressingMode::Invalid.store16(&mut state, &mut bus, 0xbeef);
}

#[test]
#[should_panic = "unreachable"]
fn test_greg_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::GReg(GReg::Bx).load8(&state, &mut bus);
}

#[test]
fn test_greg_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new();

    assert_eq!(
        AddressingMode::GReg(GReg::Cx).load16(&state, &mut bus),
        0x3344
    );
}

#[test]
#[should_panic = "unreachable"]
fn test_greg_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::GReg(GReg::Bx).store8(&mut state, &mut bus, 0x42);
}

#[test]
fn test_greg_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::GReg(GReg::Cx).store16(&mut state, &mut bus, 0xbeef);

    let mut expected = state_with_registers();
    expected.set_greg(GReg::Cx, 0xbeef);

    assert_registers_eq(&state, &expected);
    assert!(bus.mem.is_empty());
}

#[test]
fn test_greg_msb_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new();

    assert_eq!(
        AddressingMode::GRegMsb(GReg::Cx).load8(&state, &mut bus),
        0x33
    );
}

#[test]
#[should_panic = "unreachable"]
fn test_greg_msb_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::GRegMsb(GReg::Cx).load16(&state, &mut bus);
}

#[test]
fn test_greg_msb_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::GRegMsb(GReg::Cx).store8(&mut state, &mut bus, 0x42);

    let mut expected = state_with_registers();
    expected.set_greg(GReg::Cx, 0x4244);

    assert_registers_eq(&state, &expected);
    assert!(bus.mem.is_empty());
}

#[test]
#[should_panic = "unreachable"]
fn test_greg_msb_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::GRegMsb(GReg::Cx).store16(&mut state, &mut bus, 0xbeef);
}

#[test]
fn test_greg_lsb_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new();

    assert_eq!(
        AddressingMode::GRegLsb(GReg::Dx).load8(&state, &mut bus),
        0x66
    );
}

#[test]
#[should_panic = "unreachable"]
fn test_greg_lsb_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::GRegLsb(GReg::Dx).load16(&state, &mut bus);
}

#[test]
fn test_greg_lsb_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::GRegLsb(GReg::Dx).store8(&mut state, &mut bus, 0x42);

    let mut expected = state_with_registers();
    expected.set_greg(GReg::Dx, 0x5542);

    assert_registers_eq(&state, &expected);
    assert!(bus.mem.is_empty());
}

#[test]
#[should_panic = "unreachable"]
fn test_greg_lsb_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::GRegLsb(GReg::Dx).store16(&mut state, &mut bus, 0xbeef);
}

#[test]
#[should_panic = "unreachable"]
fn test_ireg_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::IReg(IReg::Si).load8(&state, &mut bus);
}

#[test]
fn test_ireg_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new();

    assert_eq!(
        AddressingMode::IReg(IReg::Si).load16(&state, &mut bus),
        0x0030
    );
}

#[test]
#[should_panic = "unreachable"]
fn test_ireg_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::IReg(IReg::Si).store8(&mut state, &mut bus, 0x42);
}

#[test]
fn test_ireg_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::IReg(IReg::Si).store16(&mut state, &mut bus, 0xbeef);

    let mut expected = state_with_registers();
    expected.set_ireg(IReg::Si, 0xbeef);

    assert_registers_eq(&state, &expected);
    assert!(bus.mem.is_empty());
}

#[test]
#[should_panic = "unreachable"]
fn test_sreg_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::SReg(SReg::Es).load8(&state, &mut bus);
}

#[test]
fn test_sreg_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new();

    assert_eq!(
        AddressingMode::SReg(SReg::Es).load16(&state, &mut bus),
        0x2000
    );
}

#[test]
#[should_panic = "unreachable"]
fn test_sreg_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::SReg(SReg::Es).store8(&mut state, &mut bus, 0x42);
}

#[test]
fn test_sreg_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    AddressingMode::SReg(SReg::Es).store16(&mut state, &mut bus, 0xbeef);

    let mut expected = state_with_registers();
    expected.set_sreg(SReg::Es, 0xbeef);

    assert_registers_eq(&state, &expected);
    assert!(bus.mem.is_empty());
}

#[test]
fn test_direct_indexed_offset_wraparound() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x1000, 0x0020, 0x42);

    let mode = AddressingMode::DirectIndexed {
        seg: SReg::Ds,
        addr: 0xfff0,
        index: IReg::Si,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_direct_indexed_base_rel_offset_wraparound() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x1000, 0x0030, 0x42);

    let mode = AddressingMode::DirectIndexedBaseRel {
        seg: SReg::Ds,
        addr: 0xff00,
        index: IReg::Si,
        base: BaseReg::Bx,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_direct_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x2000, 0x1234, 0x42);

    let mode = AddressingMode::Direct {
        seg: SReg::Es,
        addr: 0x1234,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_direct_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_16(0x2000, 0x1234, 0xbeef);

    let mode = AddressingMode::Direct {
        seg: SReg::Es,
        addr: 0x1234,
    };

    assert_eq!(mode.load16(&state, &mut bus), 0xbeef);
}

#[test]
fn test_direct_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::Direct {
        seg: SReg::Es,
        addr: 0x1234,
    };
    mode.store8(&mut state, &mut bus, 0x42);

    assert_eq!(bus.mem8_at(0x2000, 0x1234), Some(0x42));
    assert_eq!(bus.mem.len(), 1);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_direct_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::Direct {
        seg: SReg::Es,
        addr: 0x1234,
    };
    mode.store16(&mut state, &mut bus, 0xbeef);

    assert_eq!(bus.mem16_at(0x2000, 0x1234), Some(0xbeef));
    assert_eq!(bus.mem.len(), 2);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_direct_indexed_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x1000, 0x1030, 0x42);

    let mode = AddressingMode::DirectIndexed {
        seg: SReg::Ds,
        addr: 0x1000,
        index: IReg::Si,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_direct_indexed_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_16(0x1000, 0x1030, 0xbeef);

    let mode = AddressingMode::DirectIndexed {
        seg: SReg::Ds,
        addr: 0x1000,
        index: IReg::Si,
    };

    assert_eq!(mode.load16(&state, &mut bus), 0xbeef);
}

#[test]
fn test_direct_indexed_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::DirectIndexed {
        seg: SReg::Ds,
        addr: 0x1000,
        index: IReg::Si,
    };
    mode.store8(&mut state, &mut bus, 0x42);

    assert_eq!(bus.mem8_at(0x1000, 0x1030), Some(0x42));
    assert_eq!(bus.mem.len(), 1);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_direct_indexed_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::DirectIndexed {
        seg: SReg::Ds,
        addr: 0x1000,
        index: IReg::Si,
    };
    mode.store16(&mut state, &mut bus, 0xbeef);

    assert_eq!(bus.mem16_at(0x1000, 0x1030), Some(0xbeef));
    assert_eq!(bus.mem.len(), 2);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_indexed_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x3000, 0x0004, 0x42);

    let mode = AddressingMode::Indexed {
        seg: SReg::Ss,
        index: IReg::Di,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_indexed_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_16(0x3000, 0x0004, 0xbeef);

    let mode = AddressingMode::Indexed {
        seg: SReg::Ss,
        index: IReg::Di,
    };

    assert_eq!(mode.load16(&state, &mut bus), 0xbeef);
}

#[test]
fn test_indexed_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::Indexed {
        seg: SReg::Ss,
        index: IReg::Di,
    };
    mode.store8(&mut state, &mut bus, 0x42);

    assert_eq!(bus.mem8_at(0x3000, 0x0004), Some(0x42));
    assert_eq!(bus.mem.len(), 1);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_indexed_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::Indexed {
        seg: SReg::Ss,
        index: IReg::Di,
    };
    mode.store16(&mut state, &mut bus, 0xbeef);

    assert_eq!(bus.mem16_at(0x3000, 0x0004), Some(0xbeef));
    assert_eq!(bus.mem.len(), 2);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_direct_base_rel_bx_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x1000, 0x1100, 0x42);

    let mode = AddressingMode::DirectBaseRel {
        seg: SReg::Ds,
        addr: 0x1000,
        base: BaseReg::Bx,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_direct_base_rel_bx_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_16(0x1000, 0x1100, 0xbeef);

    let mode = AddressingMode::DirectBaseRel {
        seg: SReg::Ds,
        addr: 0x1000,
        base: BaseReg::Bx,
    };

    assert_eq!(mode.load16(&state, &mut bus), 0xbeef);
}

#[test]
fn test_direct_base_rel_bx_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::DirectBaseRel {
        seg: SReg::Ds,
        addr: 0x1000,
        base: BaseReg::Bx,
    };
    mode.store8(&mut state, &mut bus, 0x42);

    assert_eq!(bus.mem8_at(0x1000, 0x1100), Some(0x42));
    assert_eq!(bus.mem.len(), 1);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_direct_base_rel_bx_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::DirectBaseRel {
        seg: SReg::Ds,
        addr: 0x1000,
        base: BaseReg::Bx,
    };
    mode.store16(&mut state, &mut bus, 0xbeef);

    assert_eq!(bus.mem16_at(0x1000, 0x1100), Some(0xbeef));
    assert_eq!(bus.mem.len(), 2);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_direct_base_rel_bp_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x3000, 0x1200, 0x42);

    let mode = AddressingMode::DirectBaseRel {
        seg: SReg::Ss,
        addr: 0x1000,
        base: BaseReg::Bp,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_direct_base_rel_bp_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_16(0x3000, 0x1200, 0xbeef);

    let mode = AddressingMode::DirectBaseRel {
        seg: SReg::Ss,
        addr: 0x1000,
        base: BaseReg::Bp,
    };

    assert_eq!(mode.load16(&state, &mut bus), 0xbeef);
}

#[test]
fn test_direct_base_rel_bp_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::DirectBaseRel {
        seg: SReg::Ss,
        addr: 0x1000,
        base: BaseReg::Bp,
    };
    mode.store8(&mut state, &mut bus, 0x42);

    assert_eq!(bus.mem8_at(0x3000, 0x1200), Some(0x42));
    assert_eq!(bus.mem.len(), 1);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_direct_base_rel_bp_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::DirectBaseRel {
        seg: SReg::Ss,
        addr: 0x1000,
        base: BaseReg::Bp,
    };
    mode.store16(&mut state, &mut bus, 0xbeef);

    assert_eq!(bus.mem16_at(0x3000, 0x1200), Some(0xbeef));
    assert_eq!(bus.mem.len(), 2);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_indexed_base_rel_bx_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x2000, 0x0130, 0x42);

    let mode = AddressingMode::IndexedBaseRel {
        seg: SReg::Es,
        index: IReg::Si,
        base: BaseReg::Bx,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_indexed_base_rel_bx_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_16(0x2000, 0x0130, 0xbeef);

    let mode = AddressingMode::IndexedBaseRel {
        seg: SReg::Es,
        index: IReg::Si,
        base: BaseReg::Bx,
    };

    assert_eq!(mode.load16(&state, &mut bus), 0xbeef);
}

#[test]
fn test_indexed_base_rel_bx_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::IndexedBaseRel {
        seg: SReg::Es,
        index: IReg::Si,
        base: BaseReg::Bx,
    };
    mode.store8(&mut state, &mut bus, 0x42);

    assert_eq!(bus.mem8_at(0x2000, 0x0130), Some(0x42));
    assert_eq!(bus.mem.len(), 1);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_indexed_base_rel_bx_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::IndexedBaseRel {
        seg: SReg::Es,
        index: IReg::Si,
        base: BaseReg::Bx,
    };
    mode.store16(&mut state, &mut bus, 0xbeef);

    assert_eq!(bus.mem16_at(0x2000, 0x0130), Some(0xbeef));
    assert_eq!(bus.mem.len(), 2);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_indexed_base_rel_bp_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x3000, 0x0204, 0x42);

    let mode = AddressingMode::IndexedBaseRel {
        seg: SReg::Ss,
        index: IReg::Di,
        base: BaseReg::Bp,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_indexed_base_rel_bp_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_16(0x3000, 0x0204, 0xbeef);

    let mode = AddressingMode::IndexedBaseRel {
        seg: SReg::Ss,
        index: IReg::Di,
        base: BaseReg::Bp,
    };

    assert_eq!(mode.load16(&state, &mut bus), 0xbeef);
}

#[test]
fn test_indexed_base_rel_bp_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::IndexedBaseRel {
        seg: SReg::Ss,
        index: IReg::Di,
        base: BaseReg::Bp,
    };
    mode.store8(&mut state, &mut bus, 0x42);

    assert_eq!(bus.mem8_at(0x3000, 0x0204), Some(0x42));
    assert_eq!(bus.mem.len(), 1);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_indexed_base_rel_bp_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::IndexedBaseRel {
        seg: SReg::Ss,
        index: IReg::Di,
        base: BaseReg::Bp,
    };
    mode.store16(&mut state, &mut bus, 0xbeef);

    assert_eq!(bus.mem16_at(0x3000, 0x0204), Some(0xbeef));
    assert_eq!(bus.mem.len(), 2);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_base_rel_bx_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x1000, 0x0100, 0x42);

    let mode = AddressingMode::BaseRel {
        seg: SReg::Ds,
        base: BaseReg::Bx,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_base_rel_bx_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_16(0x1000, 0x0100, 0xbeef);

    let mode = AddressingMode::BaseRel {
        seg: SReg::Ds,
        base: BaseReg::Bx,
    };

    assert_eq!(mode.load16(&state, &mut bus), 0xbeef);
}

#[test]
fn test_base_rel_bx_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::BaseRel {
        seg: SReg::Ds,
        base: BaseReg::Bx,
    };
    mode.store8(&mut state, &mut bus, 0x42);

    assert_eq!(bus.mem8_at(0x1000, 0x0100), Some(0x42));
    assert_eq!(bus.mem.len(), 1);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_base_rel_bx_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::BaseRel {
        seg: SReg::Ds,
        base: BaseReg::Bx,
    };
    mode.store16(&mut state, &mut bus, 0xbeef);

    assert_eq!(bus.mem16_at(0x1000, 0x0100), Some(0xbeef));
    assert_eq!(bus.mem.len(), 2);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_base_rel_bp_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x3000, 0x0200, 0x42);

    let mode = AddressingMode::BaseRel {
        seg: SReg::Ss,
        base: BaseReg::Bp,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_base_rel_bp_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_16(0x3000, 0x0200, 0xbeef);

    let mode = AddressingMode::BaseRel {
        seg: SReg::Ss,
        base: BaseReg::Bp,
    };

    assert_eq!(mode.load16(&state, &mut bus), 0xbeef);
}

#[test]
fn test_base_rel_bp_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::BaseRel {
        seg: SReg::Ss,
        base: BaseReg::Bp,
    };
    mode.store8(&mut state, &mut bus, 0x42);

    assert_eq!(bus.mem8_at(0x3000, 0x0200), Some(0x42));
    assert_eq!(bus.mem.len(), 1);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_base_rel_bp_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::BaseRel {
        seg: SReg::Ss,
        base: BaseReg::Bp,
    };
    mode.store16(&mut state, &mut bus, 0xbeef);

    assert_eq!(bus.mem16_at(0x3000, 0x0200), Some(0xbeef));
    assert_eq!(bus.mem.len(), 2);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_direct_indexed_base_rel_bx_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x2000, 0x1130, 0x42);

    let mode = AddressingMode::DirectIndexedBaseRel {
        seg: SReg::Es,
        addr: 0x1000,
        index: IReg::Si,
        base: BaseReg::Bx,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_direct_indexed_base_rel_bx_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_16(0x2000, 0x1130, 0xbeef);

    let mode = AddressingMode::DirectIndexedBaseRel {
        seg: SReg::Es,
        addr: 0x1000,
        index: IReg::Si,
        base: BaseReg::Bx,
    };

    assert_eq!(mode.load16(&state, &mut bus), 0xbeef);
}

#[test]
fn test_direct_indexed_base_rel_bx_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::DirectIndexedBaseRel {
        seg: SReg::Es,
        addr: 0x1000,
        index: IReg::Si,
        base: BaseReg::Bx,
    };
    mode.store8(&mut state, &mut bus, 0x42);

    assert_eq!(bus.mem8_at(0x2000, 0x1130), Some(0x42));
    assert_eq!(bus.mem.len(), 1);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_direct_indexed_base_rel_bx_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::DirectIndexedBaseRel {
        seg: SReg::Es,
        addr: 0x1000,
        index: IReg::Si,
        base: BaseReg::Bx,
    };
    mode.store16(&mut state, &mut bus, 0xbeef);

    assert_eq!(bus.mem16_at(0x2000, 0x1130), Some(0xbeef));
    assert_eq!(bus.mem.len(), 2);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_direct_indexed_base_rel_bp_read8() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_8(0x3000, 0x1204, 0x42);

    let mode = AddressingMode::DirectIndexedBaseRel {
        seg: SReg::Ss,
        addr: 0x1000,
        index: IReg::Di,
        base: BaseReg::Bp,
    };

    assert_eq!(mode.load8(&state, &mut bus), 0x42);
}

#[test]
fn test_direct_indexed_base_rel_bp_read16() {
    let state = state_with_registers();
    let mut bus = BusFixture::new().with_mem_16(0x3000, 0x1204, 0xbeef);

    let mode = AddressingMode::DirectIndexedBaseRel {
        seg: SReg::Ss,
        addr: 0x1000,
        index: IReg::Di,
        base: BaseReg::Bp,
    };

    assert_eq!(mode.load16(&state, &mut bus), 0xbeef);
}

#[test]
fn test_direct_indexed_base_rel_bp_store8() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::DirectIndexedBaseRel {
        seg: SReg::Ss,
        addr: 0x1000,
        index: IReg::Di,
        base: BaseReg::Bp,
    };
    mode.store8(&mut state, &mut bus, 0x42);

    assert_eq!(bus.mem8_at(0x3000, 0x1204), Some(0x42));
    assert_eq!(bus.mem.len(), 1);
    assert_registers_eq(&state, &state_with_registers());
}

#[test]
fn test_direct_indexed_base_rel_bp_store16() {
    let mut state = state_with_registers();
    let mut bus = BusFixture::new();

    let mode = AddressingMode::DirectIndexedBaseRel {
        seg: SReg::Ss,
        addr: 0x1000,
        index: IReg::Di,
        base: BaseReg::Bp,
    };
    mode.store16(&mut state, &mut bus, 0xbeef);

    assert_eq!(bus.mem16_at(0x3000, 0x1204), Some(0xbeef));
    assert_eq!(bus.mem.len(), 2);
    assert_registers_eq(&state, &state_with_registers());
}
