use crate::audio::no86::{
    register::{GReg, IReg, SReg},
    state::{FLAG_CHARS, FLAG_POS_C, FLAG_POS_S, FLAG_POS_Z},
};

#[allow(unused)]
#[derive(Clone, Copy, strum::Display)]

pub enum Operand {
    ModRM,
    ModM,
    ModReg,
    ModSReg,
    Relative,
    Immediate,
    ImmediateSignExtend,
    Indexed(IReg, SReg),
    GReg(GReg),
    GRegMsb(GReg),
    GRegLsb(GReg),
    IReg(IReg),
    SReg(SReg),
    Implied(u16),
}

#[derive(Clone, Copy, Default)]
pub enum OperandList {
    #[default]
    Nullary,
    Unary(Operand),
    Binary(Operand, Operand),
}

#[derive(Clone, Copy, Default)]
pub enum OpWidth {
    #[default]
    W16,
    W8,
}

#[derive(Clone, Copy, Default, PartialEq, strum::Display)]
#[strum(serialize_all = "UPPERCASE")]
pub enum Opcode {
    #[default]
    Invalid,
    Grp1,
    Grp2,
    Grp4,
    Grp5,
    Add,
    And,
    Call,
    Cmp,
    Dec,
    In,
    Inc,
    Iret,
    Jcxz,
    Jge,
    Jmp,
    Jmpa,
    Jnx(u16),
    Jx(u16),
    Lea,
    Lods,
    Loop,
    Mov,
    Nop,
    Out,
    Or,
    Pop,
    Push,
    Ret,
    Ror,
    Sar,
    Sub,
    Xor,
}

impl Opcode {
    pub fn disassemble(&self) -> String {
        match *self {
            Self::Jx(flag) => format!("J{}", FLAG_CHARS[flag as usize].to_ascii_uppercase()),
            Self::Jnx(flag) => format!("JN{}", FLAG_CHARS[flag as usize].to_ascii_uppercase()),
            _ => format!("{}", self),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct InstructionDesc {
    pub opcode: Opcode,
    pub operands: OperandList,
    pub width: OpWidth,
}

impl InstructionDesc {
    const fn new(opcode: Opcode, operands: OperandList, width: OpWidth) -> Self {
        Self {
            opcode,
            operands,
            width,
        }
    }

    const fn undefined() -> Self {
        Self {
            opcode: Opcode::Invalid,
            operands: OperandList::Nullary,
            width: OpWidth::W16,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct InstructionGrp {
    pub opcode: Opcode,
    pub operands: Option<OperandList>,
    pub width: Option<OpWidth>,
}

#[allow(unused)]
impl InstructionGrp {
    const fn new(opcode: Opcode) -> Self {
        Self {
            opcode,
            operands: None,
            width: None,
        }
    }

    const fn with_operands(self, operands: OperandList) -> Self {
        Self {
            operands: Some(operands),
            ..self
        }
    }

    const fn with_width(self, width: OpWidth) -> Self {
        Self {
            width: Some(width),
            ..self
        }
    }

    const fn undefined() -> Self {
        Self::new(Opcode::Invalid)
    }

    pub fn merge(&self, desc: &InstructionDesc) -> InstructionDesc {
        InstructionDesc {
            opcode: self.opcode,
            operands: self.operands.unwrap_or(desc.operands),
            width: self.width.unwrap_or(desc.width),
        }
    }
}

pub const INSTRUCTIONS: [InstructionDesc; 256] = [
    // 0x00
    InstructionDesc::new(
        Opcode::Add,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W8,
    ),
    // 0x01
    InstructionDesc::new(
        Opcode::Add,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W16,
    ),
    // 0x02
    InstructionDesc::new(
        Opcode::Add,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W8,
    ),
    // 0x03
    InstructionDesc::new(
        Opcode::Add,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W16,
    ),
    // 0x04
    InstructionDesc::new(
        Opcode::Add,
        OperandList::Binary(Operand::GRegLsb(GReg::Ax), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x05
    InstructionDesc::new(
        Opcode::Add,
        OperandList::Binary(Operand::GReg(GReg::Ax), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0x06
    InstructionDesc::new(
        Opcode::Push,
        OperandList::Unary(Operand::SReg(SReg::Es)),
        OpWidth::W16,
    ),
    // 0x07
    InstructionDesc::new(
        Opcode::Pop,
        OperandList::Unary(Operand::SReg(SReg::Es)),
        OpWidth::W16,
    ),
    // 0x08
    InstructionDesc::new(
        Opcode::Or,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W8,
    ),
    // 0x09
    InstructionDesc::new(
        Opcode::Or,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W16,
    ),
    // 0x0a
    InstructionDesc::new(
        Opcode::Or,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W8,
    ),
    // 0x0b
    InstructionDesc::new(
        Opcode::Or,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W16,
    ),
    // 0x0c
    InstructionDesc::new(
        Opcode::Or,
        OperandList::Binary(Operand::GRegLsb(GReg::Ax), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x0d
    InstructionDesc::new(
        Opcode::Or,
        OperandList::Binary(Operand::GReg(GReg::Ax), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0x0e
    InstructionDesc::new(
        Opcode::Push,
        OperandList::Unary(Operand::SReg(SReg::Cs)),
        OpWidth::W16,
    ),
    // 0x0f
    InstructionDesc::undefined(),
    // 0x10
    InstructionDesc::undefined(),
    // 0x11
    InstructionDesc::undefined(),
    // 0x12
    InstructionDesc::undefined(),
    // 0x13
    InstructionDesc::undefined(),
    // 0x14
    InstructionDesc::undefined(),
    // 0x15
    InstructionDesc::undefined(),
    // 0x16
    InstructionDesc::undefined(),
    // 0x17
    InstructionDesc::undefined(),
    // 0x18
    InstructionDesc::undefined(),
    // 0x19
    InstructionDesc::undefined(),
    // 0x1a
    InstructionDesc::undefined(),
    // 0x1b
    InstructionDesc::undefined(),
    // 0x1c
    InstructionDesc::undefined(),
    // 0x1d
    InstructionDesc::undefined(),
    // 0x1e
    InstructionDesc::new(
        Opcode::Push,
        OperandList::Unary(Operand::SReg(SReg::Ds)),
        OpWidth::W16,
    ),
    // 0x1f
    InstructionDesc::new(
        Opcode::Pop,
        OperandList::Unary(Operand::SReg(SReg::Ds)),
        OpWidth::W16,
    ),
    // 0x20
    InstructionDesc::new(
        Opcode::And,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W8,
    ),
    // 0x21
    InstructionDesc::new(
        Opcode::And,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W16,
    ),
    // 0x22
    InstructionDesc::new(
        Opcode::And,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W8,
    ),
    // 0x23
    InstructionDesc::new(
        Opcode::And,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W16,
    ),
    // 0x24
    InstructionDesc::new(
        Opcode::And,
        OperandList::Binary(Operand::GRegLsb(GReg::Ax), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x25
    InstructionDesc::new(
        Opcode::And,
        OperandList::Binary(Operand::GReg(GReg::Ax), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0x26
    InstructionDesc::undefined(),
    // 0x27
    InstructionDesc::undefined(),
    // 0x28
    InstructionDesc::new(
        Opcode::Sub,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W8,
    ),
    // 0x29
    InstructionDesc::new(
        Opcode::Sub,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W16,
    ),
    // 0x2a
    InstructionDesc::new(
        Opcode::Sub,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W8,
    ),
    // 0x2b
    InstructionDesc::new(
        Opcode::Sub,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W16,
    ),
    // 0x2c
    InstructionDesc::new(
        Opcode::Sub,
        OperandList::Binary(Operand::GRegLsb(GReg::Ax), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x2d
    InstructionDesc::new(
        Opcode::Sub,
        OperandList::Binary(Operand::GReg(GReg::Ax), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0x2e
    InstructionDesc::undefined(),
    // 0x2f
    InstructionDesc::undefined(),
    // 0x30
    InstructionDesc::new(
        Opcode::Xor,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W8,
    ),
    // 0x31
    InstructionDesc::new(
        Opcode::Xor,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W16,
    ),
    // 0x32
    InstructionDesc::new(
        Opcode::Xor,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W8,
    ),
    // 0x33
    InstructionDesc::new(
        Opcode::Xor,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W16,
    ),
    // 0x34
    InstructionDesc::new(
        Opcode::Xor,
        OperandList::Binary(Operand::GRegLsb(GReg::Ax), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x35
    InstructionDesc::new(
        Opcode::Xor,
        OperandList::Binary(Operand::GReg(GReg::Ax), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0x36
    InstructionDesc::undefined(),
    // 0x37
    InstructionDesc::undefined(),
    // 0x38
    InstructionDesc::new(
        Opcode::Cmp,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W8,
    ),
    // 0x39
    InstructionDesc::new(
        Opcode::Cmp,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W16,
    ),
    // 0x3a
    InstructionDesc::new(
        Opcode::Cmp,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W8,
    ),
    // 0x3b
    InstructionDesc::new(
        Opcode::Cmp,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W16,
    ),
    // 0x3c
    InstructionDesc::new(
        Opcode::Cmp,
        OperandList::Binary(Operand::GRegLsb(GReg::Ax), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x3d
    InstructionDesc::new(
        Opcode::Cmp,
        OperandList::Binary(Operand::GReg(GReg::Ax), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0x3e
    InstructionDesc::undefined(),
    // 0x3f
    InstructionDesc::undefined(),
    // 0x40
    InstructionDesc::new(
        Opcode::Inc,
        OperandList::Unary(Operand::GReg(GReg::Ax)),
        OpWidth::W16,
    ),
    // 0x41
    InstructionDesc::new(
        Opcode::Inc,
        OperandList::Unary(Operand::GReg(GReg::Cx)),
        OpWidth::W16,
    ),
    // 0x42
    InstructionDesc::new(
        Opcode::Inc,
        OperandList::Unary(Operand::GReg(GReg::Dx)),
        OpWidth::W16,
    ),
    // 0x43
    InstructionDesc::new(
        Opcode::Inc,
        OperandList::Unary(Operand::GReg(GReg::Bx)),
        OpWidth::W16,
    ),
    // 0x44
    InstructionDesc::new(
        Opcode::Inc,
        OperandList::Unary(Operand::IReg(IReg::Sp)),
        OpWidth::W16,
    ),
    // 0x45
    InstructionDesc::new(
        Opcode::Inc,
        OperandList::Unary(Operand::IReg(IReg::Bp)),
        OpWidth::W16,
    ),
    // 0x46
    InstructionDesc::new(
        Opcode::Inc,
        OperandList::Unary(Operand::IReg(IReg::Si)),
        OpWidth::W16,
    ),
    // 0x47
    InstructionDesc::new(
        Opcode::Inc,
        OperandList::Unary(Operand::IReg(IReg::Di)),
        OpWidth::W16,
    ),
    // 0x48
    InstructionDesc::new(
        Opcode::Dec,
        OperandList::Unary(Operand::GReg(GReg::Ax)),
        OpWidth::W16,
    ),
    // 0x49
    InstructionDesc::new(
        Opcode::Dec,
        OperandList::Unary(Operand::GReg(GReg::Cx)),
        OpWidth::W16,
    ), // 0x4a
    InstructionDesc::new(
        Opcode::Dec,
        OperandList::Unary(Operand::GReg(GReg::Dx)),
        OpWidth::W16,
    ), // 0x4b
    InstructionDesc::new(
        Opcode::Dec,
        OperandList::Unary(Operand::GReg(GReg::Bx)),
        OpWidth::W16,
    ), // 0x4c
    InstructionDesc::new(
        Opcode::Dec,
        OperandList::Unary(Operand::IReg(IReg::Sp)),
        OpWidth::W16,
    ), // 0x4d
    InstructionDesc::new(
        Opcode::Dec,
        OperandList::Unary(Operand::IReg(IReg::Bp)),
        OpWidth::W16,
    ), // 0x4e
    InstructionDesc::new(
        Opcode::Dec,
        OperandList::Unary(Operand::IReg(IReg::Si)),
        OpWidth::W16,
    ), // 0x4f
    InstructionDesc::new(
        Opcode::Dec,
        OperandList::Unary(Operand::IReg(IReg::Di)),
        OpWidth::W16,
    ), // 0x50
    InstructionDesc::new(
        Opcode::Push,
        OperandList::Unary(Operand::GReg(GReg::Ax)),
        OpWidth::W16,
    ),
    // 0x51
    InstructionDesc::new(
        Opcode::Push,
        OperandList::Unary(Operand::GReg(GReg::Cx)),
        OpWidth::W16,
    ),
    // 0x52
    InstructionDesc::new(
        Opcode::Push,
        OperandList::Unary(Operand::GReg(GReg::Dx)),
        OpWidth::W16,
    ),
    // 0x53
    InstructionDesc::new(
        Opcode::Push,
        OperandList::Unary(Operand::GReg(GReg::Bx)),
        OpWidth::W16,
    ),
    // 0x54
    InstructionDesc::new(
        Opcode::Push,
        OperandList::Unary(Operand::IReg(IReg::Sp)),
        OpWidth::W16,
    ),
    // 0x55
    InstructionDesc::new(
        Opcode::Push,
        OperandList::Unary(Operand::IReg(IReg::Bp)),
        OpWidth::W16,
    ),
    // 0x56
    InstructionDesc::new(
        Opcode::Push,
        OperandList::Unary(Operand::IReg(IReg::Si)),
        OpWidth::W16,
    ),
    // 0x57
    InstructionDesc::new(
        Opcode::Push,
        OperandList::Unary(Operand::IReg(IReg::Di)),
        OpWidth::W16,
    ),
    // 0x58
    InstructionDesc::new(
        Opcode::Pop,
        OperandList::Unary(Operand::GReg(GReg::Ax)),
        OpWidth::W16,
    ),
    // 0x59
    InstructionDesc::new(
        Opcode::Pop,
        OperandList::Unary(Operand::GReg(GReg::Cx)),
        OpWidth::W16,
    ),
    // 0x5a
    InstructionDesc::new(
        Opcode::Pop,
        OperandList::Unary(Operand::GReg(GReg::Dx)),
        OpWidth::W16,
    ),
    // 0x5b
    InstructionDesc::new(
        Opcode::Pop,
        OperandList::Unary(Operand::GReg(GReg::Bx)),
        OpWidth::W16,
    ),
    // 0x5c
    InstructionDesc::new(
        Opcode::Pop,
        OperandList::Unary(Operand::IReg(IReg::Sp)),
        OpWidth::W16,
    ),
    // 0x5d
    InstructionDesc::new(
        Opcode::Pop,
        OperandList::Unary(Operand::IReg(IReg::Bp)),
        OpWidth::W16,
    ),
    // 0x5e
    InstructionDesc::new(
        Opcode::Pop,
        OperandList::Unary(Operand::IReg(IReg::Si)),
        OpWidth::W16,
    ),
    // 0x5f
    InstructionDesc::new(
        Opcode::Pop,
        OperandList::Unary(Operand::IReg(IReg::Di)),
        OpWidth::W16,
    ),
    // 0x60
    InstructionDesc::undefined(),
    // 0x61
    InstructionDesc::undefined(),
    // 0x62
    InstructionDesc::undefined(),
    // 0x63
    InstructionDesc::undefined(),
    // 0x64
    InstructionDesc::undefined(),
    // 0x65
    InstructionDesc::undefined(),
    // 0x66
    InstructionDesc::undefined(),
    // 0x67
    InstructionDesc::undefined(),
    // 0x68
    InstructionDesc::undefined(),
    // 0x69
    InstructionDesc::undefined(),
    // 0x6a
    InstructionDesc::undefined(),
    // 0x6b
    InstructionDesc::undefined(),
    // 0x6c
    InstructionDesc::undefined(),
    // 0x6d
    InstructionDesc::undefined(),
    // 0x6e
    InstructionDesc::undefined(),
    // 0x6f
    InstructionDesc::undefined(),
    // 0x70
    InstructionDesc::undefined(),
    // 0x71
    InstructionDesc::undefined(),
    // 0x72
    InstructionDesc::new(
        Opcode::Jx(FLAG_POS_C),
        OperandList::Unary(Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x73
    InstructionDesc::new(
        Opcode::Jnx(FLAG_POS_C),
        OperandList::Unary(Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x74
    InstructionDesc::new(
        Opcode::Jx(FLAG_POS_Z),
        OperandList::Unary(Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x75
    InstructionDesc::new(
        Opcode::Jnx(FLAG_POS_Z),
        OperandList::Unary(Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x76
    InstructionDesc::undefined(),
    // 0x77
    InstructionDesc::undefined(),
    // 0x78
    InstructionDesc::new(
        Opcode::Jx(FLAG_POS_S),
        OperandList::Unary(Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x79
    InstructionDesc::new(
        Opcode::Jnx(FLAG_POS_S),
        OperandList::Unary(Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x7a
    InstructionDesc::undefined(),
    // 0x7b
    InstructionDesc::undefined(),
    // 0x7c
    InstructionDesc::undefined(),
    // 0x7d
    InstructionDesc::new(
        Opcode::Jge,
        OperandList::Unary(Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x7e
    InstructionDesc::undefined(),
    // 0x7f
    InstructionDesc::undefined(),
    // 0x80
    InstructionDesc::new(
        Opcode::Grp1,
        OperandList::Binary(Operand::ModRM, Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x81
    InstructionDesc::new(
        Opcode::Grp1,
        OperandList::Binary(Operand::ModRM, Operand::Immediate),
        OpWidth::W16,
    ),
    // 0x82
    InstructionDesc::new(
        Opcode::Grp1,
        OperandList::Binary(Operand::ModRM, Operand::Immediate),
        OpWidth::W8,
    ),
    // 0x83
    InstructionDesc::new(
        Opcode::Grp1,
        OperandList::Binary(Operand::ModRM, Operand::ImmediateSignExtend),
        OpWidth::W16,
    ),
    // 0x84
    InstructionDesc::undefined(),
    // 0x85
    InstructionDesc::undefined(),
    // 0x86
    InstructionDesc::undefined(),
    // 0x87
    InstructionDesc::undefined(),
    // 0x88
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W8,
    ),
    // 0x89
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::ModRM, Operand::ModReg),
        OpWidth::W16,
    ),
    // 0x8a
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W8,
    ),
    // 0x8b
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::ModReg, Operand::ModRM),
        OpWidth::W16,
    ),
    // 0x8c
    InstructionDesc::undefined(),
    // 0x8d
    InstructionDesc::new(
        Opcode::Lea,
        OperandList::Binary(Operand::ModReg, Operand::ModM),
        OpWidth::W16,
    ),
    // 0x8e
    InstructionDesc::undefined(),
    // 0x8f
    InstructionDesc::undefined(),
    // 0x90
    InstructionDesc::new(Opcode::Nop, OperandList::Nullary, OpWidth::W8),
    // 0x91
    InstructionDesc::undefined(),
    // 0x92
    InstructionDesc::undefined(),
    // 0x93
    InstructionDesc::undefined(),
    // 0x94
    InstructionDesc::undefined(),
    // 0x95
    InstructionDesc::undefined(),
    // 0x96
    InstructionDesc::undefined(),
    // 0x97
    InstructionDesc::undefined(),
    // 0x98
    InstructionDesc::undefined(),
    // 0x99
    InstructionDesc::undefined(),
    // 0x9a
    InstructionDesc::undefined(),
    // 0x9b
    InstructionDesc::undefined(),
    // 0x9c
    InstructionDesc::undefined(),
    // 0x9d
    InstructionDesc::undefined(),
    // 0x9e
    InstructionDesc::undefined(),
    // 0x9f
    InstructionDesc::undefined(),
    // 0xa0
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GRegLsb(GReg::Ax), Operand::Relative),
        OpWidth::W8,
    ),
    // 0xa1
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GReg(GReg::Ax), Operand::Relative),
        OpWidth::W16,
    ),
    // 0xa2
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::Relative, Operand::GRegLsb(GReg::Ax)),
        OpWidth::W8,
    ),
    // 0xa3
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::Relative, Operand::GReg(GReg::Ax)),
        OpWidth::W16,
    ),
    // 0xa4
    InstructionDesc::undefined(),
    // 0xa5
    InstructionDesc::undefined(),
    // 0xa6
    InstructionDesc::undefined(),
    // 0xa7
    InstructionDesc::undefined(),
    // 0xa8
    InstructionDesc::undefined(),
    // 0xa9
    InstructionDesc::undefined(),
    // 0xaa
    InstructionDesc::undefined(),
    // 0xab
    InstructionDesc::undefined(),
    // 0xac
    InstructionDesc::new(
        Opcode::Lods,
        OperandList::Binary(
            Operand::GRegLsb(GReg::Ax),
            Operand::Indexed(IReg::Si, SReg::Ds),
        ),
        OpWidth::W8,
    ),
    // 0xad
    InstructionDesc::new(
        Opcode::Lods,
        OperandList::Binary(
            Operand::GReg(GReg::Ax),
            Operand::Indexed(IReg::Si, SReg::Ds),
        ),
        OpWidth::W16,
    ),
    // 0xae
    InstructionDesc::undefined(),
    // 0xaf
    InstructionDesc::undefined(),
    // 0xb0
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GRegLsb(GReg::Ax), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xb1
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GRegLsb(GReg::Cx), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xb2
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GRegLsb(GReg::Dx), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xb3
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GRegLsb(GReg::Bx), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xb4
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GRegMsb(GReg::Ax), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xb5
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GRegMsb(GReg::Cx), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xb6
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GRegMsb(GReg::Dx), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xb7
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GRegMsb(GReg::Bx), Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xb8
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GReg(GReg::Ax), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0xb9
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GReg(GReg::Cx), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0xba
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GReg(GReg::Dx), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0xbb
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::GReg(GReg::Bx), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0xbc
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::IReg(IReg::Sp), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0xbd
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::IReg(IReg::Bp), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0xbe
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::IReg(IReg::Si), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0xbf
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::IReg(IReg::Di), Operand::Immediate),
        OpWidth::W16,
    ),
    // 0xc0
    InstructionDesc::undefined(),
    // 0xc1
    InstructionDesc::undefined(),
    // 0xc2
    InstructionDesc::undefined(),
    // 0xc3
    InstructionDesc::new(Opcode::Ret, OperandList::Nullary, OpWidth::W16),
    // 0xc4
    InstructionDesc::undefined(),
    // 0xc5
    InstructionDesc::undefined(),
    // 0xc6
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::ModRM, Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xc7
    InstructionDesc::new(
        Opcode::Mov,
        OperandList::Binary(Operand::ModRM, Operand::Immediate),
        OpWidth::W16,
    ),
    // 0xc8
    InstructionDesc::undefined(),
    // 0xc9
    InstructionDesc::undefined(),
    // 0xca
    InstructionDesc::undefined(),
    // 0xcb
    InstructionDesc::undefined(),
    // 0xcc
    InstructionDesc::undefined(),
    // 0xcd
    InstructionDesc::undefined(),
    // 0xce
    InstructionDesc::undefined(),
    // 0xcf
    InstructionDesc::new(Opcode::Iret, OperandList::Nullary, OpWidth::W8),
    // 0xd0
    InstructionDesc::new(
        Opcode::Grp2,
        OperandList::Binary(Operand::ModRM, Operand::Implied(1)),
        OpWidth::W8,
    ),
    // 0xd1
    InstructionDesc::new(
        Opcode::Grp2,
        OperandList::Binary(Operand::ModRM, Operand::Implied(1)),
        OpWidth::W16,
    ),
    // 0xd2
    InstructionDesc::new(
        Opcode::Grp2,
        OperandList::Binary(Operand::ModRM, Operand::GRegLsb(GReg::Cx)),
        OpWidth::W8,
    ),
    // 0xd3
    InstructionDesc::new(
        Opcode::Grp2,
        OperandList::Binary(Operand::ModRM, Operand::GRegLsb(GReg::Cx)),
        OpWidth::W16,
    ),
    // 0xd4
    InstructionDesc::undefined(),
    // 0xd5
    InstructionDesc::undefined(),
    // 0xd6
    InstructionDesc::undefined(),
    // 0xd7
    InstructionDesc::undefined(),
    // 0xd8
    InstructionDesc::undefined(),
    // 0xd9
    InstructionDesc::undefined(),
    // 0xda
    InstructionDesc::undefined(),
    // 0xdb
    InstructionDesc::undefined(),
    // 0xdc
    InstructionDesc::undefined(),
    // 0xdd
    InstructionDesc::undefined(),
    // 0xde
    InstructionDesc::undefined(),
    // 0xdf
    InstructionDesc::undefined(),
    // 0xe0
    InstructionDesc::undefined(),
    // 0xe1
    InstructionDesc::undefined(),
    // 0xe2
    InstructionDesc::new(
        Opcode::Loop,
        OperandList::Unary(Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xe3
    InstructionDesc::new(
        Opcode::Jcxz,
        OperandList::Unary(Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xe4
    InstructionDesc::undefined(),
    // 0xe5
    InstructionDesc::undefined(),
    // 0xe6
    InstructionDesc::undefined(),
    // 0xe7
    InstructionDesc::undefined(),
    // 0xe8
    InstructionDesc::new(
        Opcode::Call,
        OperandList::Unary(Operand::Immediate),
        OpWidth::W16,
    ),
    // 0xe9
    InstructionDesc::new(
        Opcode::Jmp,
        OperandList::Unary(Operand::Immediate),
        OpWidth::W16,
    ),
    // 0xea
    InstructionDesc::undefined(),
    // 0xeb
    InstructionDesc::new(
        Opcode::Jmp,
        OperandList::Unary(Operand::Immediate),
        OpWidth::W8,
    ),
    // 0xec
    InstructionDesc::new(
        Opcode::In,
        OperandList::Binary(Operand::GRegLsb(GReg::Ax), Operand::GReg(GReg::Dx)),
        OpWidth::W8,
    ),
    // 0xed
    InstructionDesc::new(
        Opcode::In,
        OperandList::Binary(Operand::GReg(GReg::Ax), Operand::GReg(GReg::Dx)),
        OpWidth::W16,
    ),
    // 0xee
    InstructionDesc::new(
        Opcode::Out,
        OperandList::Binary(Operand::GReg(GReg::Dx), Operand::GRegLsb(GReg::Ax)),
        OpWidth::W8,
    ),
    // 0xef
    InstructionDesc::new(
        Opcode::Out,
        OperandList::Binary(Operand::GReg(GReg::Dx), Operand::GReg(GReg::Ax)),
        OpWidth::W16,
    ),
    // 0xf0
    InstructionDesc::undefined(),
    // 0xf1
    InstructionDesc::undefined(),
    // 0xf2
    InstructionDesc::undefined(),
    // 0xf3
    InstructionDesc::undefined(),
    // 0xf4
    InstructionDesc::undefined(),
    // 0xf5
    InstructionDesc::undefined(),
    // 0xf6
    InstructionDesc::undefined(),
    // 0xf7
    InstructionDesc::undefined(),
    // 0xf8
    InstructionDesc::undefined(),
    // 0xf9
    InstructionDesc::undefined(),
    // 0xfa
    InstructionDesc::undefined(),
    // 0xfb
    InstructionDesc::undefined(),
    // 0xfc
    InstructionDesc::undefined(),
    // 0xfd
    InstructionDesc::undefined(),
    // 0xfe
    InstructionDesc::new(
        Opcode::Grp4,
        OperandList::Unary(Operand::ModRM),
        OpWidth::W8,
    ),
    // 0xff
    InstructionDesc::new(
        Opcode::Grp5,
        OperandList::Unary(Operand::ModRM),
        OpWidth::W16,
    ),
];

pub const INSTRUCTIONS_GRP1: [InstructionGrp; 8] = [
    // 0x00
    InstructionGrp::new(Opcode::Add),
    // 0x01
    InstructionGrp::new(Opcode::Or),
    // 0x02
    InstructionGrp::undefined(),
    // 0x03
    InstructionGrp::undefined(),
    // 0x04
    InstructionGrp::new(Opcode::And),
    // 0x05
    InstructionGrp::new(Opcode::Sub),
    // 0x06
    InstructionGrp::undefined(),
    // 0x07
    InstructionGrp::new(Opcode::Cmp),
];

pub const INSTRUCTIONS_GRP2: [InstructionGrp; 8] = [
    // 0x00
    InstructionGrp::undefined(),
    // 0x01
    InstructionGrp::new(Opcode::Ror),
    // 0x02
    InstructionGrp::undefined(),
    // 0x03
    InstructionGrp::undefined(),
    // 0x04
    InstructionGrp::undefined(),
    // 0x05
    InstructionGrp::undefined(),
    // 0x06
    InstructionGrp::undefined(),
    // 0x07
    InstructionGrp::new(Opcode::Sar),
];

pub const INSTRUCTIONS_GRP4: [InstructionGrp; 8] = [
    // 0x00
    InstructionGrp::new(Opcode::Inc),
    // 0x01
    InstructionGrp::new(Opcode::Dec),
    // 0x02
    InstructionGrp::undefined(),
    // 0x03
    InstructionGrp::undefined(),
    // 0x04
    InstructionGrp::undefined(),
    // 0x05
    InstructionGrp::undefined(),
    // 0x06
    InstructionGrp::undefined(),
    // 0x07
    InstructionGrp::undefined(),
];

pub const INSTRUCTIONS_GRP5: [InstructionGrp; 8] = [
    // 0x00
    InstructionGrp::new(Opcode::Inc),
    // 0x01
    InstructionGrp::new(Opcode::Dec),
    // 0x02
    InstructionGrp::undefined(),
    // 0x03
    InstructionGrp::undefined(),
    // 0x04
    InstructionGrp::new(Opcode::Jmpa),
    // 0x05
    InstructionGrp::undefined(),
    // 0x06
    InstructionGrp::undefined(),
    // 0x07
    InstructionGrp::undefined(),
];
