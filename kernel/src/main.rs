#![feature(abi_x86_interrupt)]
#![feature(core_intrinsics)]
#![allow(static_mut_refs)]
#![allow(internal_features)]
#![no_std]
#![no_main]
extern crate alloc;

pub mod drivers;
pub mod klib;
pub mod sys;

use crate::drivers::serial::{COM1, SerialPort};
use crate::sys::mem::{PAGE_ALLOCATOR, PMEM_OFFSET};
use bootloader_api::BootloaderConfig;
use bootloader_api::config::Mapping;
use bootloader_api::info::MemoryRegionKind;
use core::alloc::{GlobalAlloc, Layout};
use core::intrinsics::volatile_store;
use core::panic::PanicInfo;
use spin::Mutex;
use x86_64::PhysAddr;
use x86_64::structures::paging::{FrameAllocator, PhysFrame};

pub static BOOTLOADER_CONFIG: BootloaderConfig = {
    let mut config = BootloaderConfig::new_default();
    config.mappings.page_table_recursive = Some(Mapping::Dynamic);
    config.mappings.physical_memory = None;
    config
};

bootloader_api::entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

static mut BOOT_INFO: Option<&'static mut bootloader_api::BootInfo> = None;

pub fn boot_info() -> &'static mut bootloader_api::BootInfo {
    unsafe { BOOT_INFO.as_mut().unwrap() }
}

fn kernel_main(boot_info_: &'static mut bootloader_api::BootInfo) -> ! {
    unsafe {
        BOOT_INFO = Some(boot_info_);
    }
    // DO NOT EDIT ABOVE

    COM1.write_string("Hello, World\r\n");

    COM1.write_string("Memory Regions:\r\n");
    for entry in boot_info().memory_regions.iter() {
        COM1.write_string("start: 0x");
        COM1.write_hex(entry.start);
        COM1.write_string(", end: 0x");
        COM1.write_hex(entry.end);
        COM1.write_string(", kind: ");
        match entry.kind {
            MemoryRegionKind::Usable => COM1.write_string("usable\r\n"),
            MemoryRegionKind::Bootloader => COM1.write_string("bootloader\r\n"),
            MemoryRegionKind::UnknownUefi(_) => COM1.write_string("unknown uefi\r\n"),
            MemoryRegionKind::UnknownBios(_) => COM1.write_string("unknown bios\r\n"),
            _ => COM1.write_string("unknown kind\r\n"),
        }
    }

    if let Some(framebuffer) = boot_info().framebuffer.as_mut() {
        for color in framebuffer.buffer_mut().chunks_mut(3) {
            color[0] = 0xff;
            color[1] = 0xff;
            color[2] = 0x00;
        }
    }

    sys::init();

    let frame = PAGE_ALLOCATOR.lock().allocate_frame();
    if let Some(frame) = frame {
        COM1.write_string("Allocated frame at: 0x");
        COM1.write_hex(frame.start_address().as_u64());
        COM1.write_string("\r\n");
    } else {
        COM1.write_string("Failed to allocate frame\r\n");
    }

    let frame2 = PAGE_ALLOCATOR.lock().allocate_frame();
    if let Some(frame2) = frame2 {
        COM1.write_string("Allocated frame at: 0x");
        COM1.write_hex(frame2.start_address().as_u64());
        COM1.write_string("\r\n");
    } else {
        COM1.write_string("Failed to allocate frame\r\n");
    }

    if let Some(frame) = frame {
        PAGE_ALLOCATOR.lock().free_frame(frame);
    }

    if let Some(frame2) = frame2 {
        PAGE_ALLOCATOR.lock().free_frame(frame2);
    }

    if let Some(framebuffer) = boot_info().framebuffer.as_mut() {
        for color in framebuffer.buffer_mut().chunks_mut(3) {
            color[0] = 0x00;
            color[1] = 0xff;
            color[2] = 0x00;
        }
    }

    loop {}
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    if let Some(msg) = info.message().as_str() {
        COM1.write_string("Panic: ");
        COM1.write_string(msg);
        COM1.write_string("\r\n");
    } else {
        COM1.write_string("Panic!\r\n");
    }
    if let Some(loc) = info.location() {
        COM1.write_string("In file: ");
        COM1.write_string(loc.file());
        COM1.write_string("\r\n");
        COM1.write_string("At line: ");
        COM1.write_int(loc.line() as u64);
        COM1.write_string("\r\n");
    }

    if let Some(framebuffer) = boot_info().framebuffer.as_mut() {
        for color in framebuffer.buffer_mut().chunks_mut(3) {
            color[0] = 0x00;
            color[1] = 0x00;
            color[2] = 0xff;
        }
    }

    loop {}
}

struct BadAllocator {}

unsafe impl GlobalAlloc for BadAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let size = layout.size();
        if size > 4096 {
            panic!("Alloc size is too large");
        }

        let Some(page) = PAGE_ALLOCATOR.lock().allocate_page() else {
            panic!("Failed to allocate page");
        };

        page.start_address().as_mut_ptr()
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        PAGE_ALLOCATOR
            .lock()
            .free_frame(PhysFrame::containing_address(PhysAddr::new(
                ptr as u64 - PMEM_OFFSET,
            )));
    }
}

#[global_allocator]
static GLOBAL_ALLOCATOR: BadAllocator = BadAllocator {};
