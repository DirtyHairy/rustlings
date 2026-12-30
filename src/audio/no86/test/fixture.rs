use std::collections::BTreeMap;

use crate::audio::no86::bus::Bus;

pub struct BusFixture {
    pub mem: BTreeMap<(u16, u16), u8>,
    pub io: BTreeMap<u16, u8>,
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
