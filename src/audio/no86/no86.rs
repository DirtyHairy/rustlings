use anyhow::{Result, bail};

use crate::audio::no86::{
    bus::Bus,
    instruction::{Instruction, ProgramSource},
    register::{GReg, IReg, SReg},
    state::State86,
};

const SEGMENT_SIZE: usize = 0x10000;
const RAM_SIZE: usize = 0x20000;
const RAM_START: u32 = 0x80000;

pub trait IODelegate {
    fn read(&mut self, port: u16, time_musec: u64) -> Option<u8>;
    fn write(&mut self, port: u16, val: u8, time_musec: u64) -> bool;
}

#[allow(unused)]
#[derive(Default, Clone)]
enum DecodeCacheRef {
    #[default]
    Empty,
    Instruction {
        index: u16,
        len: u8,
    },
    InstructionAt(u16),
}

pub struct No86<Delegate: IODelegate> {
    bus: EmuBus<Delegate>,

    #[allow(unused)]
    decode_cache: Vec<Instruction<EmuBus<Delegate>>>,

    cs: u16,
    ss: u16,
}

pub struct EmuBus<Delegate: IODelegate> {
    ram: Vec<u8>,
    bus_transactions: u64,

    io_delegate: Delegate,

    decode_cache_ref: Vec<DecodeCacheRef>,
    recycled_decode_indices: Vec<u16>,
}

impl<Delegate: IODelegate> EmuBus<Delegate> {
    pub fn new(data: &[u8], io_delegate: Delegate) -> Result<Self> {
        if data.len() > SEGMENT_SIZE {
            bail!("data size exceeds segment size: {}", data.len());
        }

        let mut ram: Vec<u8> = vec![0; RAM_SIZE];
        ram[0..data.len()].copy_from_slice(data);

        Ok(Self {
            io_delegate,
            ram,
            bus_transactions: 0,
            decode_cache_ref: vec![Default::default(); SEGMENT_SIZE],
            recycled_decode_indices: Vec::new(),
        })
    }

    #[inline]
    pub fn register_transactions(&mut self, count: u64) {
        self.bus_transactions += count;
    }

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
        if phys_addr < RAM_START {
            return;
        }

        if phys_addr < RAM_START + 0x10000
            && !matches!(
                self.decode_cache_ref[(phys_addr - RAM_START) as usize],
                DecodeCacheRef::Empty
            )
        {
            #[cfg(debug_assertions)]
            eprintln!(
                "self modifying code found at {:#06x}",
                phys_addr - RAM_START
            );

            self.invalidate_execution_cache((phys_addr - RAM_START) as u16);
        }

        if let Some(v) = self.ram.get_mut(phys_addr as usize - RAM_START as usize) {
            *v = val;
        }
    }

    fn invalidate_execution_cache(&mut self, mut addr: u16) {
        if let DecodeCacheRef::InstructionAt(a) = self.decode_cache_ref[addr as usize] {
            addr = a;

            assert!(!matches!(
                self.decode_cache_ref[addr as usize],
                DecodeCacheRef::InstructionAt(_)
            ));
        }

        let DecodeCacheRef::Instruction { index, len } = self.decode_cache_ref[addr as usize]
        else {
            return;
        };

        for i in 0..len {
            self.decode_cache_ref[addr.wrapping_add(i as u16) as usize] = DecodeCacheRef::Empty;
        }

        self.recycled_decode_indices.push(index);
    }

    #[inline]
    fn time_musec(&self) -> u64 {
        // we assume 1 million transactions per second as a crude way to estimate
        // elapsed time
        self.bus_transactions
    }
}

impl<Delegate: IODelegate> Bus for EmuBus<Delegate> {
    fn load8(&mut self, seg: u16, addr: u16) -> u8 {
        self.bus_transactions += 1;

        let phys_addr = ((seg as u32) << 4) + addr as u32;

        self.read_phys(phys_addr)
    }

    fn load16(&mut self, seg: u16, addr: u16) -> u16 {
        self.bus_transactions += 1;

        let phys_addr_lsb = ((seg as u32) << 4) + addr as u32;
        let phys_addr_msb = ((seg as u32) << 4) + addr.wrapping_add(1) as u32;

        let lsb = self.read_phys(phys_addr_lsb);
        let msb = self.read_phys(phys_addr_msb);

        lsb as u16 | ((msb as u16) << 8)
    }

    fn store8(&mut self, seg: u16, addr: u16, val: u8) {
        self.bus_transactions += 1;

        let phys_addr = ((seg as u32) << 4) + addr as u32;

        self.write_phys(phys_addr, val);
    }

    fn store16(&mut self, seg: u16, addr: u16, val: u16) {
        self.bus_transactions += 1;

        let phys_addr_lsb = ((seg as u32) << 4) + addr as u32;
        let phys_addr_msb = ((seg as u32) << 4) + addr.wrapping_add(1) as u32;

        self.write_phys(phys_addr_lsb, val as u8);
        self.write_phys(phys_addr_msb, (val >> 8) as u8);
    }

    fn io_load8(&mut self, port: u16) -> u8 {
        self.bus_transactions += 1;

        if let Some(val) = self.io_delegate.read(port, self.time_musec()) {
            return val;
        }

        #[cfg(debug_assertions)]
        eprintln!("unhandled I/O read from port {:#06x}", port);

        0
    }

    fn io_load16(&mut self, port: u16) -> u16 {
        let lsb = self.io_load8(port);
        let msb = self.io_load8(port.wrapping_add(1));

        lsb as u16 | ((msb as u16) << 8)
    }

    fn io_store8(&mut self, port: u16, val: u8) {
        self.bus_transactions += 1;

        if !self.io_delegate.write(port, val, self.time_musec()) {
            #[cfg(debug_assertions)]
            eprintln!("unhandled I/O write {:#04x} to port {:#06x}", val, port);
        }
    }

    fn io_store16(&mut self, port: u16, val: u16) {
        self.io_store8(port, val as u8);
        self.io_store8(port.wrapping_add(1), (val >> 8) as u8);
    }
}

struct DecodeSource<'a, Delegate: IODelegate> {
    bus: &'a mut EmuBus<Delegate>,
    state: &'a mut State86,
}

impl<'a, Delegate: IODelegate> DecodeSource<'a, Delegate> {
    pub fn new(bus: &'a mut EmuBus<Delegate>, state: &'a mut State86) -> Self {
        Self { bus, state }
    }
}

impl<'a, Delegate: IODelegate> ProgramSource for DecodeSource<'a, Delegate> {
    fn next(&mut self) -> u8 {
        let ip = self.state.get_ireg(IReg::Ip);

        let val = self.bus.load8(self.state.get_sreg(SReg::Cs), ip);
        self.state.set_ireg(IReg::Ip, ip.wrapping_add(1));

        val
    }
}

impl<Delegate: IODelegate> No86<Delegate> {
    pub fn new(data: &[u8], io_delegate: Delegate) -> Result<Self> {
        let bus = EmuBus::new(data, io_delegate)?;

        Ok(Self {
            bus,
            decode_cache: Vec::new(),
            cs: (RAM_START >> 4) as u16,
            ss: (RAM_START >> 4) as u16 + 0x1000,
        })
    }

    #[cfg(feature = "no86_trace")]
    pub fn run(&mut self, ah: u8, al: u8, instruction_limit: usize) -> Result<State86> {
        let mut state = self.prepare_state(ah, al);
        let mut instruction_count = 0;

        #[cfg(feature = "no86_trace_state")]
        {
            println!("{}", state);
            println!();
        }

        loop {
            let mut source = DecodeSource::new(&mut self.bus, &mut state);

            let ip = source.state.get_ireg(IReg::Ip);
            let (instruction, metadata, _) = Instruction::decode(&mut source)?;

            if instruction.is_iret() {
                println!("stopped at IRET");
                println!("memory: 0xed = {:#04x}", self.bus.ram[0xed]);
                println!("memory: 0xf0 = {:#04x}", self.bus.ram[0xf0]);
                println!("memory: 0xee = {:#04x}", self.bus.ram[0xee]);
                return Ok(state);
            }

            println!("{:#06x}: {}", ip, metadata.disassemble());

            instruction.execute(&mut state, &mut self.bus);

            #[cfg(feature = "no86_trace_state")]
            {
                println!();
                println!("{}", state);
                println!()
            }

            instruction_count += 1;
            if instruction_count > instruction_limit {
                bail!("instruction count exceeded");
            }
        }
    }

    #[cfg(not(feature = "no86_trace"))]
    pub fn run(&mut self, ah: u8, al: u8, instruction_limit: usize) -> Result<State86> {
        let mut state = self.prepare_state(ah, al);
        let mut instruction_count: usize = 0;

        loop {
            let mut uncacheable_instruction_slot: Option<Instruction<EmuBus<Delegate>>> = None;
            let instruction = cached_or_decode(
                self.cs,
                &mut self.bus,
                &mut self.decode_cache,
                &mut uncacheable_instruction_slot,
                &mut state,
            )?;

            if instruction.is_iret() {
                return Ok(state);
            }

            instruction.execute(&mut state, &mut self.bus);

            instruction_count += 1;
            if instruction_count > instruction_limit {
                bail!("instruction count exceeded");
            }
        }
    }

    pub fn io_delegate(&mut self) -> &mut Delegate {
        &mut self.bus.io_delegate
    }

    fn prepare_state(&self, ah: u8, al: u8) -> State86 {
        let mut state: State86 = Default::default();

        state.set_sreg(SReg::Cs, self.cs);
        state.set_sreg(SReg::Es, self.cs);
        state.set_sreg(SReg::Ds, self.cs);
        state.set_sreg(SReg::Ss, self.ss);
        state.set_ireg(IReg::Sp, 0xfffe);

        state.set_greg_msb(GReg::Ax, ah);
        state.set_greg_lsb(GReg::Ax, al);

        state
    }
}

#[allow(unused)]
fn cached_or_decode<'a, Delegate: IODelegate>(
    cs: u16,
    bus: &mut EmuBus<Delegate>,
    decode_cache: &'a mut Vec<Instruction<EmuBus<Delegate>>>,
    uncacheable_instruction_slot: &'a mut Option<Instruction<EmuBus<Delegate>>>,

    state: &mut State86,
) -> Result<&'a Instruction<EmuBus<Delegate>>> {
    if state.get_sreg(SReg::Cs) != cs {
        #[cfg(debug_assertions)]
        eprintln!(
            "executing instruction from unexpected segment {:#06x}",
            state.get_sreg(SReg::Cs)
        );

        *uncacheable_instruction_slot = Some(decode(bus, state)?.0);
        return Ok(uncacheable_instruction_slot.as_ref().unwrap());
    }

    let ip = state.get_ireg(IReg::Ip);

    match bus.decode_cache_ref[ip as usize] {
        DecodeCacheRef::Instruction { index, len } => {
            state.set_ireg(IReg::Ip, ip.wrapping_add(len as u16));
            bus.register_transactions(len as u64);

            return Ok(&decode_cache[index as usize]);
        }
        DecodeCacheRef::InstructionAt(_) => {
            #[cfg(debug_assertions)]
            eprintln!("overlapping instructions at {:#06x}", ip);

            bus.invalidate_execution_cache(ip);
        }
        DecodeCacheRef::Empty => (),
    }

    let (instruction, len) = decode(bus, state)?;

    let index = if let Some(index) = bus.recycled_decode_indices.pop() {
        decode_cache[index as usize] = instruction;

        index
    } else {
        decode_cache.push(instruction);
        (decode_cache.len() - 1) as u16
    };

    bus.decode_cache_ref[ip as usize] = DecodeCacheRef::Instruction { index, len };

    for i in 1..len as u16 {
        let addr = ip.wrapping_add(i);
        if !matches!(bus.decode_cache_ref[addr as usize], DecodeCacheRef::Empty) {
            #[cfg(debug_assertions)]
            eprintln!("overlapping instructions at {:#06x}", addr);

            bus.invalidate_execution_cache(addr);
        }

        bus.decode_cache_ref[addr as usize] = DecodeCacheRef::InstructionAt(ip);
    }
    Ok(&decode_cache[index as usize])
}

#[allow(unused)]
fn decode<Delegate: IODelegate>(
    bus: &mut EmuBus<Delegate>,
    state: &mut State86,
) -> Result<(Instruction<EmuBus<Delegate>>, u8)> {
    let mut source = DecodeSource::new(bus, state);

    let (instruction, _, bytes_read) = Instruction::decode(&mut source)?;
    Ok((instruction, bytes_read))
}
