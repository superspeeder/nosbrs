use lazy_static::lazy_static;
use x86_64::instructions::port::{PortRead, PortWrite};

pub struct SerialPort {
    port: u16,
}

lazy_static! {
    pub static ref COM1: SerialPort = SerialPort::init(0x3f8);
}

impl SerialPort {
    pub fn init(port: u16) -> Self {
        let port = Self { port };
        unsafe {
            port.pout(1, 0x00);
            port.pout(3, 0x80);
            port.pout(0, 0x03);
            port.pout(1, 0x00);
            port.pout(3, 0x03);
            port.pout(2, 0xC7);
            port.pout(4, 0x0B);
            port.pout(4, 0x1E);
            port.pout(0, 0xAE);
            if (port.pin(0) != 0xAE) {
                panic!("Faulty serial port");
            }
            port.pout(4, 0x0F);
        }

        port
    }

    #[inline]
    unsafe fn pout(&self, reg_idx: u16, value: u8) {
        unsafe {
            PortWrite::write_to_port(self.port + reg_idx, value);
        }
    }

    #[inline]
    unsafe fn pin(&self, reg_idx: u16) -> u8 {
        unsafe { PortRead::read_from_port(self.port + reg_idx) }
    }

    #[inline]
    fn is_serial_received(&self) -> bool {
        unsafe { (self.pin(5) & 1) == 1 }
    }

    #[inline]
    fn is_transmit_empty(&self) -> bool {
        unsafe { (self.pin(5) & 0x20) == 0x20 }
    }

    #[inline]
    pub fn read_byte(&self) -> u8 {
        while !self.is_serial_received() {}
        unsafe { self.pin(0) }
    }

    #[inline]
    pub fn write_byte(&self, byte: u8) {
        while !self.is_transmit_empty() {}
        unsafe { self.pout(0, byte); }
    }

    #[inline]
    pub fn write_string(&self, string: &str) {
        self.write_bytes(string.as_bytes());
    }

    #[inline]
    pub fn write_int(&self, int: u64) {
        let dig = int % 10;
        let rem = int / 10;
        if rem > 0 {
            self.write_int(rem);
        }
        self.write_byte((dig as u8) + '0' as u8);
    }

    #[inline]
    pub fn write_oct(&self, int: u64) {
        let dig = int % 8;
        let rem = int / 8;
        if rem > 0 {
            self.write_oct(rem);
        }
        self.write_byte((dig as u8) + '0' as u8);
    }

    #[inline]
    pub fn write_hex(&self, int: u64) {
        let dig = int % 16;
        let rem = int / 16;
        if rem > 0 {
            self.write_hex(rem);
        }

        if dig < 10 {
            self.write_byte((dig as u8) + '0' as u8);
        } else {
            self.write_byte((dig as u8) + 'A' as u8);
        }
    }

    #[inline]
    pub fn write_bytes(&self, bytes: &[u8]) {
        for byte in bytes {
            self.write_byte(*byte)
        }
    }
}
