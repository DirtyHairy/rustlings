pub trait Bus {
    fn load8(&mut self, seg: u16, addr: u16) -> u8;
    fn load16(&mut self, seg: u16, addr: u16) -> u16;

    fn store8(&mut self, seg: u16, addr: u16, val: u8);
    fn store16(&mut self, seg: u16, addr: u16, val: u16);

    fn io_load8(&mut self, port: u16) -> u8;
    fn io_load16(&mut self, port: u16) -> u16;

    fn io_store8(&mut self, port: u16, val: u8);
    fn io_store16(&mut self, port: u16, val: u16);
}
