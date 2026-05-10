pub mod mem;
pub mod interrupts;
pub mod gdt;
pub mod tss;
pub mod vmem;

pub fn init() {
    gdt::init();
    interrupts::init();
    mem::init();
}

