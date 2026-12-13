pub trait Bus {
    fn load8(&self, seg: u16, addr: u16) -> u8;
    fn load16(&self, seg: u16, addr: u16) -> u16;

    fn store8(&mut self, seg: u16, addr: u16, val: u8);
    fn store16(&mut self, seg: u16, addr: u16, val: u16);
}
