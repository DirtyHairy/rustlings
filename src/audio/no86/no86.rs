use anyhow::{Result, bail};

use crate::audio::no86::{
    bus::Bus,
    instruction::{Instruction, ProgramSource},
    register::{GReg, IReg, SReg},
    state::State86,
};

const RAM_SIZE: usize = 0x20000;
const RAM_START: u32 = 0x80000;

pub struct Emulator {
    ram: Vec<u8>,
}

pub struct EmuBus<'a> {
    ram: &'a mut Vec<u8>,
}

impl EmuBus<'_> {
    fn read_phys(&self, phys_addr: u32) -> u8 {
        if phys_addr >= RAM_START {
            self.ram
                .get(phys_addr as usize - RAM_START as usize)
                .copied()
                .unwrap_or(0)
        } else {
            0
        }
    }

    fn write_phys(&mut self, phys_addr: u32, val: u8) {
        if phys_addr >= RAM_START
            && let Some(v) = self.ram.get_mut(phys_addr as usize - RAM_START as usize)
        {
            *v = val;
        }
    }
}

impl Bus for EmuBus<'_> {
    fn load8(&self, seg: u16, addr: u16) -> u8 {
        let phys_addr = ((seg as u32) << 4) + addr as u32;

        self.read_phys(phys_addr)
    }

    fn load16(&self, seg: u16, addr: u16) -> u16 {
        let phys_addr_lsb = ((seg as u32) << 4) + addr as u32;
        let phys_addr_msb = ((seg as u32) << 4) + addr.wrapping_add(1) as u32;

        let lsb = self.read_phys(phys_addr_lsb);
        let msb = self.read_phys(phys_addr_msb);

        lsb as u16 | ((msb as u16) << 8)
    }

    fn store8(&mut self, seg: u16, addr: u16, val: u8) {
        let phys_addr = ((seg as u32) << 4) + addr as u32;

        self.write_phys(phys_addr, val);
    }

    fn store16(&mut self, seg: u16, addr: u16, val: u16) {
        let phys_addr_lsb = ((seg as u32) << 4) + addr as u32;
        let phys_addr_msb = ((seg as u32) << 4) + addr.wrapping_add(1) as u32;

        self.write_phys(phys_addr_lsb, val as u8);
        self.write_phys(phys_addr_msb, (val >> 8) as u8);
    }

    fn io_load8(&self, port: u16) -> u8 {
        println!("load from IO port {:#06x}", port);
        0
    }

    fn io_load16(&self, port: u16) -> u16 {
        let lsb = self.io_load8(port);
        let msb = self.io_load8(port.wrapping_add(1));

        lsb as u16 | ((msb as u16) << 8)
    }

    fn io_store8(&mut self, port: u16, val: u8) {
        println!("write {:#04x} to IO port {:#06x}", val, port);
    }

    fn io_store16(&mut self, port: u16, val: u16) {
        self.io_store8(port, val as u8);
        self.io_store8(port.wrapping_add(1), (val >> 8) as u8);
    }
}

struct DecodeSource<'a, 'b> {
    bus: &'a mut EmuBus<'b>,
    state: &'a mut State86,
}

impl ProgramSource for DecodeSource<'_, '_> {
    fn next(&mut self) -> u8 {
        let ip = self.state.get_ireg(IReg::Ip);

        let val = self.bus.load8(self.state.get_sreg(SReg::Cs), ip);
        self.state.set_ireg(IReg::Ip, ip.wrapping_add(1));

        val
    }

    fn pos(&self) -> u32 {
        self.state.get_ireg(IReg::Ip) as u32
    }
}

impl Emulator {
    pub fn new(data: &[u8]) -> Result<Self> {
        if data.len() > RAM_SIZE {
            bail!("data size exceeds RAM size: {} > {}", data.len(), RAM_SIZE);
        }

        let mut ram: Vec<u8> = vec![0; RAM_SIZE];
        ram[0..data.len()].copy_from_slice(data);

        Ok(Self { ram })
    }

    #[cfg(feature = "no86_trace")]
    pub fn run(&mut self, ah: u8, al: u8) -> Result<()> {
        let mut state = self.prepare_state(ah, al);
        let mut bus = EmuBus { ram: &mut self.ram };

        #[cfg(feature = "no86_trace_state")]
        {
            println!("{}", state);
            println!();
        }

        loop {
            let mut source = DecodeSource {
                bus: &mut bus,
                state: &mut state,
            };

            let ip = source.state.get_ireg(IReg::Ip);
            let (instruction, metadata) = Instruction::decode(&mut source)?;

            if instruction.is_iret() {
                println!("stopped at IRET");
                println!("memory: 0xed = {:#04x}", bus.ram[0xed]);
                println!("memory: 0xf0 = {:#04x}", bus.ram[0xf0]);
                println!("memory: 0xee = {:#04x}", bus.ram[0xee]);
                return Ok(());
            }

            println!("{:#06x}: {}", ip, metadata.disassemble());

            instruction.execute(&mut state, &mut bus);

            #[cfg(feature = "no86_trace_state")]
            {
                println!("{}", state);
                println!()
            }
        }
    }

    #[cfg(not(feature = "no86_trace"))]
    pub fn run(&mut self, ah: u8, al: u8) -> Result<()> {
        let mut state = self.prepare_state(ah, al);
        let mut bus = EmuBus { ram: &mut self.ram };

        loop {
            let mut source = DecodeSource {
                bus: &mut bus,
                state: &mut state,
            };

            let (instruction, _) = Instruction::decode(&mut source)?;

            if instruction.is_iret() {
                return Ok(());
            }

            instruction.execute(&mut state, &mut bus);
        }
    }

    fn prepare_state(&self, ah: u8, al: u8) -> State86 {
        let mut state: State86 = Default::default();

        state.set_sreg(SReg::Cs, (RAM_START >> 4) as u16);
        state.set_sreg(SReg::Ss, ((RAM_START + 0x10000) >> 4) as u16);
        state.set_ireg(IReg::Sp, 0xffff);

        state.set_greg_msb(GReg::Ax, ah);
        state.set_greg_lsb(GReg::Ax, al);

        state
    }
}
