use anyhow::{Result, bail};

use crate::audio::no86::{
    addressing_mode::{AddressingMode, BaseReg},
    bus::Bus,
    execute,
    instruction_desc::{
        INSTRUCTIONS, INSTRUCTIONS_GRP1, INSTRUCTIONS_GRP2, INSTRUCTIONS_GRP4, INSTRUCTIONS_GRP5,
        InstructionDesc, OpWidth, Opcode, Operand,
        OperandList::{self, Unary},
    },
    register::{GReg, IReg, SReg},
    state::{FLAG_POS_C, FLAG_POS_S, FLAG_POS_Z, State86},
};

const MAX_INSTRUCTION_LENGTH: u8 = 10;

pub trait ProgramSource {
    fn next(&mut self) -> u8;
}

struct CheckedSource<'a, S: ProgramSource> {
    bytes_read: u8,

    source: &'a mut S,
}

impl<'a, S: ProgramSource> CheckedSource<'a, S> {
    fn new(source: &'a mut S) -> Self {
        Self {
            bytes_read: 0,
            source,
        }
    }

    fn read_byte(&mut self) -> Result<u8> {
        let val = self.source.next();

        self.bytes_read += 1;
        if self.bytes_read > MAX_INSTRUCTION_LENGTH {
            bail!("instruction exceeds max length");
        }

        Ok(val)
    }

    fn read_word(&mut self) -> Result<u16> {
        let lsb = self.read_byte()? as u16;
        let msb = self.read_byte()? as u16;

        Ok(lsb | (msb << 8))
    }
}

enum RepType {
    None,
    Rep,
    Repn,
}

pub type OpcodeFn<B> =
    fn(mode1: &AddressingMode, mode2: &AddressingMode, state: &mut State86, bus: &mut B);

pub struct Instruction<B: Bus> {
    opcode: Opcode,

    mode1: AddressingMode,
    mode2: AddressingMode,

    #[allow(unused)]
    rep: RepType,

    opcode_fn: OpcodeFn<B>,
}

pub struct InstructionMetadata {
    desc: InstructionDesc,

    mode1: AddressingMode,
    mode2: AddressingMode,
    prefix: Option<SReg>,
}

impl<B: Bus> Instruction<B> {
    pub fn decode<S: ProgramSource>(source: &mut S) -> Result<(Self, InstructionMetadata, u8)> {
        macro_rules! op_mod_any {
            () => {
                Operand::ModRM | Operand::ModReg | Operand::ModSReg | Operand::ModM
            };
        }

        macro_rules! op_mod_mem {
            () => {
                Operand::ModRM | Operand::ModM
            };
        }

        macro_rules! op_list_binary_unordered {
            ($op1:pat, $op2:pat) => {
                OperandList::Binary($op1, $op2) | OperandList::Binary($op2, $op1)
            };
        }

        let mut source = CheckedSource::new(source);

        let mut instruction: u8;
        let mut rep: RepType = RepType::None;
        let mut prefix: Option<SReg> = None;

        loop {
            instruction = source.read_byte()?;

            match instruction {
                0xf3 => rep = RepType::Rep,
                0xf2 => rep = RepType::Repn,
                0x2e => prefix = Some(SReg::Cs),
                0x3e => prefix = Some(SReg::Ds),
                0x26 => prefix = Some(SReg::Es),
                0x36 => prefix = Some(SReg::Ss),
                _ => break,
            };
        }

        if !matches!(rep, RepType::None) {
            bail!("REP is not supported");
        }

        let mut desc = INSTRUCTIONS[instruction as usize];

        let mut modrm: u8 = 0;
        let mut grp: u8 = 0;

        // All GRP opcodes come with at least one operand that requires a modrm byte,
        // so this check is sufficient to read and decode modrm in all cases.
        if matches!(
            desc.operands,
            Unary(op_mod_any!()) | op_list_binary_unordered!(op_mod_any!(), _)
        ) {
            modrm = source.read_byte()?;
            grp = (modrm >> 3) & 0x07;
        }

        match desc.opcode {
            Opcode::Grp1 => desc = INSTRUCTIONS_GRP1[grp as usize].merge(&desc),
            Opcode::Grp2 => desc = INSTRUCTIONS_GRP2[grp as usize].merge(&desc),
            Opcode::Grp4 => desc = INSTRUCTIONS_GRP4[grp as usize].merge(&desc),
            Opcode::Grp5 => desc = INSTRUCTIONS_GRP5[grp as usize].merge(&desc),
            _ => (),
        };

        if desc.opcode == Opcode::Invalid {
            bail!(
                "invalid or unsupported instruction {:#04x} {:#04x}",
                instruction,
                modrm
            );
        }

        let mut mode_mem: Option<AddressingMode> = None;
        if matches!(
            desc.operands,
            Unary(op_mod_mem!()) | op_list_binary_unordered!(op_mod_mem!(), _)
        ) {
            mode_mem = Some(compile_modrm_mem(modrm, &mut source, desc.width, prefix)?);
        }

        let (mode1, mode2) = match desc.operands {
            OperandList::Nullary => (AddressingMode::Invalid, AddressingMode::Invalid),
            OperandList::Unary(op) => (
                compile_operand(op, &mut source, desc.width, prefix, modrm, mode_mem)?,
                AddressingMode::Invalid,
            ),
            OperandList::Binary(op1, op_mod_mem!()) => (
                compile_operand(op1, &mut source, desc.width, prefix, modrm, None)?,
                compile_operand(
                    Operand::ModRM,
                    &mut source,
                    desc.width,
                    prefix,
                    modrm,
                    mode_mem,
                )?,
            ),
            OperandList::Binary(op_mod_mem!(), op2) => (
                compile_operand(
                    Operand::ModRM,
                    &mut source,
                    desc.width,
                    prefix,
                    modrm,
                    mode_mem,
                )?,
                compile_operand(op2, &mut source, desc.width, prefix, modrm, None)?,
            ),
            OperandList::Binary(op1, op2) => (
                compile_operand(op1, &mut source, desc.width, prefix, modrm, None)?,
                compile_operand(op2, &mut source, desc.width, prefix, modrm, None)?,
            ),
        };

        let opcode_fn = compile_opcode_fn(desc.opcode, desc.width)?;

        let instruction = Self {
            opcode: desc.opcode,
            rep,
            mode1,
            mode2,
            opcode_fn,
        };

        let metadata = InstructionMetadata {
            desc,
            mode1,
            mode2,
            prefix,
        };

        Ok((instruction, metadata, source.bytes_read))
    }

    pub fn is_iret(&self) -> bool {
        self.opcode == Opcode::Iret
    }

    pub fn execute(&self, state: &mut State86, bus: &mut B) {
        (self.opcode_fn)(&self.mode1, &self.mode2, state, bus);
    }
}

impl InstructionMetadata {
    #[allow(unused)]
    pub fn disassemble(&self) -> String {
        match self.desc.operands {
            OperandList::Nullary => self.desc.opcode.disassemble(),
            OperandList::Unary(_) => {
                format!(
                    "{} {}",
                    self.desc.opcode.disassemble(),
                    self.mode1.disassemble(self.prefix)
                )
            }
            OperandList::Binary(_, _) => format!(
                "{} {},{}",
                self.desc.opcode.disassemble(),
                self.mode1.disassemble(self.prefix),
                self.mode2.disassemble(self.prefix)
            ),
        }
    }
}

fn compile_operand<S: ProgramSource>(
    operand: Operand,
    source: &mut CheckedSource<S>,
    width: OpWidth,
    prefix: Option<SReg>,
    modrm: u8,
    amode_mem: Option<AddressingMode>,
) -> Result<AddressingMode> {
    let amode = match operand {
        Operand::GReg(greg) => AddressingMode::GReg(greg),
        Operand::GRegLsb(greg) => AddressingMode::GRegLsb(greg),
        Operand::GRegMsb(greg) => AddressingMode::GRegMsb(greg),
        Operand::IReg(ireg) => AddressingMode::IReg(ireg),
        Operand::SReg(sreg) => AddressingMode::SReg(sreg),
        Operand::Implied(val) => AddressingMode::Immediate { val },
        Operand::Immediate => AddressingMode::Immediate {
            val: match width {
                OpWidth::W8 => source.read_byte()? as u16,
                OpWidth::W16 => source.read_word()?,
            },
        },
        Operand::Indexed(ireg, sreg) => AddressingMode::Indexed {
            seg: prefix.unwrap_or(sreg),
            index: ireg,
        },
        Operand::ImmediateSignExtend => AddressingMode::Immediate {
            val: source.read_byte()? as i8 as i16 as u16,
        },
        Operand::Relative => AddressingMode::Direct {
            seg: prefix.unwrap_or(SReg::Ds),
            addr: source.read_word()?,
        },
        Operand::ModRM => amode_mem.unwrap(),
        Operand::ModM => {
            if (modrm >> 6) != 0b11 {
                amode_mem.unwrap()
            } else {
                bail!("only memory addressing allowed here");
            }
        }
        Operand::ModReg => compile_modrm_reg(modrm, width),
        Operand::ModSReg => compile_modrm_sreg(modrm),
    };

    Ok(amode)
}

fn compile_reg(reg: u8, width: OpWidth) -> AddressingMode {
    macro_rules! if_w8 {
        ($a8:expr, $a16:expr) => {
            match width {
                OpWidth::W8 => $a8,
                OpWidth::W16 => $a16,
            }
        };
    }

    match reg {
        0b000 => if_w8!(
            AddressingMode::GRegLsb(GReg::Ax),
            AddressingMode::GReg(GReg::Ax)
        ),
        0b001 => if_w8!(
            AddressingMode::GRegLsb(GReg::Cx),
            AddressingMode::GReg(GReg::Cx)
        ),
        0b010 => if_w8!(
            AddressingMode::GRegLsb(GReg::Dx),
            AddressingMode::GReg(GReg::Dx)
        ),
        0b011 => if_w8!(
            AddressingMode::GRegLsb(GReg::Bx),
            AddressingMode::GReg(GReg::Bx)
        ),
        0b100 => if_w8!(
            AddressingMode::GRegMsb(GReg::Ax),
            AddressingMode::IReg(IReg::Sp)
        ),
        0b101 => if_w8!(
            AddressingMode::GRegMsb(GReg::Cx),
            AddressingMode::IReg(IReg::Bp)
        ),
        0b110 => if_w8!(
            AddressingMode::GRegMsb(GReg::Dx),
            AddressingMode::IReg(IReg::Si)
        ),
        0b111 => if_w8!(
            AddressingMode::GRegMsb(GReg::Bx),
            AddressingMode::IReg(IReg::Di)
        ),
        _ => unreachable!(),
    }
}

fn compile_modrm_reg(modrm: u8, width: OpWidth) -> AddressingMode {
    compile_reg((modrm >> 3) & 0x07, width)
}

fn compile_modrm_sreg(modrm: u8) -> AddressingMode {
    match (modrm >> 3) & 0x03 {
        0b00 => AddressingMode::SReg(SReg::Es),
        0b01 => AddressingMode::SReg(SReg::Cs),
        0b10 => AddressingMode::SReg(SReg::Ss),
        0b11 => AddressingMode::SReg(SReg::Ds),
        _ => unreachable!(),
    }
}

fn compile_modrm_mem<S: ProgramSource>(
    modrm: u8,
    source: &mut CheckedSource<'_, S>,
    width: OpWidth,
    prefix: Option<SReg>,
) -> Result<AddressingMode> {
    let m: u8 = modrm >> 6;
    let rm = modrm & 0x07;

    let decoded_rm = match rm {
        0b000 => (Some(BaseReg::Bx), Some(IReg::Si), SReg::Ds),
        0b001 => (Some(BaseReg::Bx), Some(IReg::Di), SReg::Ds),
        0b010 => (Some(BaseReg::Bp), Some(IReg::Si), SReg::Ss),
        0b011 => (Some(BaseReg::Bp), Some(IReg::Di), SReg::Ss),
        0b100 => (None, Some(IReg::Si), SReg::Ds),
        0b101 => (None, Some(IReg::Di), SReg::Ds),
        0b110 => (Some(BaseReg::Bp), None, SReg::Ss),
        0b111 => (Some(BaseReg::Bx), None, SReg::Ds),
        _ => unreachable!(),
    };

    let amode = match m {
        0b00 => {
            if rm == 0b110 {
                AddressingMode::Direct {
                    seg: prefix.unwrap_or(SReg::Ds),
                    addr: source.read_word()?,
                }
            } else {
                match decoded_rm {
                    (Some(base), Some(index), seg) => AddressingMode::IndexedBaseRel {
                        seg: prefix.unwrap_or(seg),
                        index,
                        base,
                    },
                    (None, Some(index), seg) => AddressingMode::Indexed {
                        seg: prefix.unwrap_or(seg),
                        index,
                    },
                    (Some(base), None, seg) => AddressingMode::BaseRel {
                        seg: prefix.unwrap_or(seg),
                        base,
                    },
                    (None, None, _) => unreachable!(),
                }
            }
        }
        0b01 => match decoded_rm {
            (Some(base), Some(index), seg) => AddressingMode::DirectIndexedBaseRel {
                seg: prefix.unwrap_or(seg),
                addr: source.read_byte()? as i8 as i16 as u16,
                index,
                base,
            },
            (None, Some(index), seg) => AddressingMode::DirectIndexed {
                seg: prefix.unwrap_or(seg),
                addr: source.read_byte()? as i8 as i16 as u16,
                index,
            },
            (Some(base), None, seg) => AddressingMode::DirectBaseRel {
                seg: prefix.unwrap_or(seg),
                addr: source.read_byte()? as i8 as i16 as u16,
                base,
            },
            (None, None, _) => unreachable!(),
        },
        0b10 => match decoded_rm {
            (Some(base), Some(index), seg) => AddressingMode::DirectIndexedBaseRel {
                seg: prefix.unwrap_or(seg),
                addr: source.read_word()?,
                index,
                base,
            },
            (None, Some(index), seg) => AddressingMode::DirectIndexed {
                seg: prefix.unwrap_or(seg),
                addr: source.read_word()?,
                index,
            },
            (Some(base), None, seg) => AddressingMode::DirectBaseRel {
                seg: prefix.unwrap_or(seg),
                addr: source.read_word()?,
                base,
            },
            (None, None, _) => unreachable!(),
        },
        0b11 => compile_reg(rm, width),
        _ => unreachable!(),
    };

    Ok(amode)
}

fn compile_opcode_fn<B: Bus>(op: Opcode, width: OpWidth) -> Result<OpcodeFn<B>> {
    macro_rules! generic_with_witdth {
        ($op:ident) => {
            match width {
                OpWidth::W8 => execute::$op::<B, u8>,
                OpWidth::W16 => execute::$op::<B, u16>,
            }
        };
    }

    macro_rules! with_width {
        ($op8:ident, $op16:ident) => {
            match width {
                OpWidth::W8 => execute::$op8::<B>,
                OpWidth::W16 => execute::$op16::<B>,
            }
        };
    }

    macro_rules! conditional_jump {
        ($op:ident for $flag:ident in [$($val:ident),+]) => {
            match $flag {
                $($val => match width {
                    OpWidth::W8 => execute::$op::<$val, B, u8>,
                    OpWidth::W16 => execute::$op::<$val, B, u16>,
                }),+
                _ => bail!("flag {:#06x} not handled", $flag)
            }
        };
    }

    let opcode_fn = match op {
        Opcode::Add => with_width!(add8, add16),
        Opcode::And => generic_with_witdth!(and),
        Opcode::Call => generic_with_witdth!(call),
        Opcode::Cmp => with_width!(cmp8, cmp16),
        Opcode::Dec => with_width!(dec8, dec16),
        Opcode::In => generic_with_witdth!(in_op),
        Opcode::Inc => with_width!(inc8, inc16),
        Opcode::Iret => execute::nop, // IRET is our exit condition, so no need to actually execute it
        Opcode::Jcxz => generic_with_witdth!(jcxz),
        Opcode::Jge => generic_with_witdth!(jge),
        Opcode::Jmp => generic_with_witdth!(jmp),
        Opcode::Jmpa => execute::jmpa,
        Opcode::Jx(flag) => conditional_jump!(jx for flag in [FLAG_POS_C, FLAG_POS_Z, FLAG_POS_S]),
        Opcode::Jnx(flag) => {
            conditional_jump!(jnx for flag in [FLAG_POS_C, FLAG_POS_Z, FLAG_POS_S])
        }
        Opcode::Lea => execute::lea,
        Opcode::Lods => generic_with_witdth!(lods),
        Opcode::Mov => generic_with_witdth!(mov),
        Opcode::Loop => generic_with_witdth!(loop_op),
        Opcode::Nop => execute::nop,
        Opcode::Out => generic_with_witdth!(out),
        Opcode::Or => generic_with_witdth!(or),
        Opcode::Pop => generic_with_witdth!(pop),
        Opcode::Push => generic_with_witdth!(push),
        Opcode::Ret => execute::ret,
        Opcode::Ror => generic_with_witdth!(ror),
        Opcode::Sar => with_width!(sar8, sar16),
        Opcode::Sub => with_width!(sub8, sub16),
        Opcode::Xor => generic_with_witdth!(xor),
        Opcode::Grp1 | Opcode::Grp2 | Opcode::Grp4 | Opcode::Grp5 => {
            unreachable!("trying to compile partially decoded group opcode")
        }
        Opcode::Invalid => unreachable!("trying to compile invalid opcode"),
    };

    Ok(opcode_fn)
}
