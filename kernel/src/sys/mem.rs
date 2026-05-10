use crate::boot_info;
use crate::drivers::serial::COM1;
use bootloader_api::info::MemoryRegionKind;
use core::arch::asm;
use core::arch::x86_64::_blsr_u64;
use core::ffi::c_void;
use core::intrinsics::{unreachable, volatile_store};
use core::ptr::NonNull;
use lazy_static::lazy_static;
use x86_64::registers::control::{Cr3, Cr4};
use x86_64::registers::rflags::RFlags;
use x86_64::structures::paging::mapper::{InvalidPageTable, MapToError};
use x86_64::structures::paging::{
    FrameAllocator, FrameDeallocator, MappedPageTable, Mapper, Page, PageTable, PageTableFlags,
    PhysFrame, RecursivePageTable, Size4KiB,
};
use x86_64::{PhysAddr, VirtAddr};

type BitmapPage = [u64; 512];

pub struct PageAllocator {
    memory_bitmaps_list: *mut *mut BitmapPage,
    bootstrapped_pages_used: usize,
    cursor: usize, // (bitmap, entry)
}

unsafe impl Sync for PageAllocator {}
unsafe impl Send for PageAllocator {}

lazy_static! {
    pub static ref PAGE_ALLOCATOR: spin::Mutex<PageAllocator> = spin::Mutex::new(PageAllocator {
        memory_bitmaps_list: core::ptr::null_mut(),
        bootstrapped_pages_used: 0,
        cursor: 0,
    });
}

pub const PMEM_OFFSET: u64 = 0xFFFF800000000000;

fn map_offset(phys: PhysAddr) -> VirtAddr {
    VirtAddr::new(phys.as_u64() + PMEM_OFFSET)
}

struct BootstrapFrameAllocator<'a>(&'a mut PageAllocator);

const fn sign_extend(n: u64, bit: u8) -> u64 {
    let mask: u64 = (1 << (64 - bit as u64)) - 1;
    let sbit: u64 = (n & (1 << (bit as u64 - 1))) >> (bit as u64 - 1);
    let smask: u64 = (sbit << (64 - bit as u64)) - sbit;
    let n = n & !mask;
    n | smask
}

unsafe impl<'a> FrameAllocator<Size4KiB> for BootstrapFrameAllocator<'a> {
    fn allocate_frame(&mut self) -> Option<PhysFrame<Size4KiB>> {
        Some(self.0.bootstrap_alloc_page())
    }
}

impl PageAllocator {
    fn bootstrap_alloc_page(&mut self) -> PhysFrame<Size4KiB> {
        let frame = boot_info()
            .memory_regions
            .iter()
            .filter(|region| region.kind == MemoryRegionKind::Usable)
            .map(|region| region.start..region.end)
            .flat_map(|range| range.step_by(0x1000))
            .map(|addr| PhysFrame::<Size4KiB>::containing_address(PhysAddr::new(addr)))
            .skip(self.bootstrapped_pages_used)
            .next();

        self.bootstrapped_pages_used += 1;

        frame.unwrap()
    }

    pub fn bootstrap(&mut self) {
        let recursive_index = boot_info().recursive_index.into_option().unwrap() as u64;
        let level_4_virt = VirtAddr::new(
            (recursive_index << 12)
                | (recursive_index << 21)
                | (recursive_index << 30)
                | (recursive_index << 39),
        );
        let level_4_pt = level_4_virt.as_mut_ptr() as *mut PageTable;

        let mut recursive_pt =
            match RecursivePageTable::new(unsafe { level_4_pt.as_mut_unchecked() }) {
                Ok(pt) => pt,
                Err(e) => {
                    match e {
                        InvalidPageTable::NotRecursive => {
                            COM1.write_string("InvalidPageTable::NotRecursive\r\n")
                        }
                        InvalidPageTable::NotActive => {
                            COM1.write_string("InvalidPageTable::NotActive\r\n")
                        }
                    }
                    panic!("RecursivePageTable::new: {}", e);
                }
            };

        let phys_memory_end = boot_info()
            .memory_regions
            .iter()
            .filter(|region| region.kind == MemoryRegionKind::Usable)
            .map(|region| region.end)
            .reduce(u64::max)
            .unwrap();

        let num_gig = phys_memory_end.div_ceil(0x40000000) as usize;
        let num_bitmap_pages = num_gig * 8;

        if num_bitmap_pages > 512 {
            COM1.write_string("num wanted: ");
            COM1.write_int(num_bitmap_pages as u64);
            COM1.write_string("\r\n");
            panic!("Too much memory");
        }

        let list_frame = self.bootstrap_alloc_page();
        unsafe {
            let mut bfa = BootstrapFrameAllocator(self);
            match recursive_pt.map_to(
                Page::containing_address(map_offset(list_frame.start_address())),
                list_frame,
                PageTableFlags::PRESENT | PageTableFlags::WRITABLE,
                &mut bfa,
            ) {
                Ok(s) => s.flush(),
                Err(e) => match e {
                    MapToError::FrameAllocationFailed => {
                        COM1.write_string("Frame alloc failed\r\n");
                        panic!("Frame alloc failed");
                    }
                    MapToError::ParentEntryHugePage => {
                        COM1.write_string("Parent is huge page\r\n");
                        panic!("Parent is huge page");
                    }
                    MapToError::PageAlreadyMapped(dest) => {
                        if dest.start_address() != list_frame.start_address() {
                            COM1.write_string("Parent is already mapped\r\n");
                            panic!("Parent is already mapped");
                        }
                    }
                },
            }
        }
        self.memory_bitmaps_list = map_offset(list_frame.start_address()).as_mut_ptr();
        COM1.write_string("Mapping ");
        COM1.write_int(num_bitmap_pages as u64);
        COM1.write_string(" pages for memory bitmaps.\r\n");
        for i in 0..num_bitmap_pages {
            let frame = self.bootstrap_alloc_page();
            unsafe {
                let mut bfa = BootstrapFrameAllocator(self);

                match recursive_pt.map_to(
                    Page::containing_address(map_offset(frame.start_address())),
                    frame,
                    PageTableFlags::PRESENT | PageTableFlags::WRITABLE,
                    &mut bfa,
                ) {
                    Ok(s) => s.flush(),
                    Err(e) => match e {
                        MapToError::FrameAllocationFailed => {
                            COM1.write_string("Frame alloc failed\r\n");
                            panic!("Frame alloc failed");
                        }
                        MapToError::ParentEntryHugePage => {
                            COM1.write_string("Parent is huge page\r\n");
                            panic!("Parent is huge page");
                        }
                        MapToError::PageAlreadyMapped(dest) => {
                            if dest.start_address() != frame.start_address() {
                                COM1.write_string("Parent is already mapped\r\n");
                                panic!("Parent is already mapped");
                            }
                        }
                    },
                }
            }

            let ptr = map_offset(frame.start_address()).as_mut_ptr() as *mut BitmapPage;
            unsafe {
                ptr.as_mut_unchecked().fill(0u64); // Initial state: All frames used (prevent system from selecting unusable frames which aren't in the memory map)
                let dest = self.memory_bitmaps_list.offset(i as isize);
                volatile_store(dest, ptr);
            }
        }

        let mut c = 0;
        COM1.write_string("Marking usable frames from memory map as free.\r\n");
        for frame in boot_info()
            .memory_regions
            .iter()
            .filter(|region| region.kind == MemoryRegionKind::Usable)
            .map(|region| region.start..region.end)
            .flat_map(|range| range.step_by(0x1000))
            .map(|addr| PhysFrame::<Size4KiB>::containing_address(PhysAddr::new(addr)))
            .filter(|frame| {
                frame.start_address().as_u64() >= boot_info().kernel_addr + boot_info().kernel_len
                    || (frame.start_address() + frame.size()).as_u64() <= boot_info().kernel_addr
            }) // filter out frames containing the kernel
            .skip(self.bootstrapped_pages_used)
        {
            unsafe {
                self.mark_free(frame);
                c += 1;
            }
        }
        COM1.write_int(c);
        COM1.write_string(" frames were marked as free (");
        COM1.write_int((c * 4096) / (1024 * 1024));
        COM1.write_string(" MiB)\r\n");
    }

    unsafe fn mark_used(&mut self, frame: PhysFrame<Size4KiB>) {
        let index = frame.start_address().as_u64() >> 12;
        let bitmap_index = index >> 15;
        let entry_index = (index >> 6) & 0x1ff;
        let bit_index = index & 0x3f;

        unsafe {
            (*self.memory_bitmaps_list.offset(bitmap_index as isize)).as_mut_unchecked()
                [entry_index as usize] &= !((1u64 << bit_index) as u64);
        }
    }

    unsafe fn mark_free(&mut self, frame: PhysFrame<Size4KiB>) {
        let index = frame.start_address().as_u64() >> 12;
        let bitmap_index = index >> 15;
        let entry_index = (index >> 6) & 0x1ff;
        let bit_index = index & 0x3f;

        unsafe {
            (*self.memory_bitmaps_list.offset(bitmap_index as isize)).as_mut_unchecked()
                [entry_index as usize] |= 1 << bit_index;
        }
    }

    unsafe fn check_available(n: u64) -> Option<u64> {
        let mut outv: u64 = 0;
        unsafe {
            asm!("bsf {x}, {y}", x = out(reg) outv, y = in(reg) n);
            if x86_64::registers::rflags::read().contains(RFlags::ZERO_FLAG) {
                None
            } else {
                Some(outv)
            }
        }
    }

    const fn bitmap_index_of(addr: u64) -> (u64, u64, u64) {
        let index = addr >> 12;
        (index >> 15, (index >> 6) & 0x1ff, index & 0x3f)
    }

    pub fn allocate_frame_hint(&mut self, hint: u64) -> Option<PhysFrame<Size4KiB>> {
        let (orig_c, orig_i, orig_b) = Self::bitmap_index_of(hint);

        {
            let bitmap =
                unsafe { (*self.memory_bitmaps_list.offset(orig_c as isize)).as_mut_unchecked() };
            {
                let entry = bitmap[orig_i as usize];
                if (entry & (1 << orig_b)) != 0 {
                    let frame_index = orig_b | (orig_i << 6) | (orig_c << 15);
                    let frame_start = frame_index << 12;
                    let frame: PhysFrame<Size4KiB> =
                        PhysFrame::containing_address(PhysAddr::new(frame_start));
                    unsafe {
                        self.mark_used(frame);
                    }
                    self.cursor = orig_c as usize;
                    return Some(frame);
                }
            }
            for j in 1..512 {
                let entry = bitmap[(j + orig_i as usize) & 0x1ff];
                if let Some(index) = unsafe { Self::check_available(entry) } {
                    let frame_index = index | (((j as u64 + orig_i) & 0x1ff) << 6) | (orig_c << 15);
                    let frame_start = frame_index << 12;
                    let frame: PhysFrame<Size4KiB> =
                        PhysFrame::containing_address(PhysAddr::new(frame_start));
                    unsafe {
                        self.mark_used(frame);
                    }
                    self.cursor = orig_c as usize;
                    return Some(frame);
                }
            }
        }

        for i in 1..512 {
            let bitmap_index = (i + orig_c as isize) & 0x1ff;
            let bitmap =
                unsafe { (*self.memory_bitmaps_list.offset(bitmap_index)).as_mut_unchecked() };

            for j in 0..512 {
                let entry = bitmap[j];
                if let Some(index) = unsafe { Self::check_available(entry) } {
                    let frame_index = index | ((j as u64) << 6) | ((bitmap_index as u64) << 15);
                    let frame_start = frame_index << 12;
                    let frame: PhysFrame<Size4KiB> =
                        PhysFrame::containing_address(PhysAddr::new(frame_start));
                    unsafe {
                        self.mark_used(frame);
                    }
                    self.cursor = bitmap_index as usize;
                    return Some(frame);
                }
            }
        }

        None
    }

    pub fn allocate_page(&mut self) -> Option<Page<Size4KiB>> {
        if let Some(frame) = self.allocate_frame() {
            let recursive_index = boot_info().recursive_index.into_option().unwrap() as u64;
            let level_4_virt = VirtAddr::new(
                (recursive_index << 12)
                    | (recursive_index << 21)
                    | (recursive_index << 30)
                    | (recursive_index << 39),
            );
            let level_4_pt = level_4_virt.as_mut_ptr() as *mut PageTable;

            let mut recursive_pt =
                match RecursivePageTable::new(unsafe { level_4_pt.as_mut_unchecked() }) {
                    Ok(pt) => pt,
                    Err(e) => {
                        match e {
                            InvalidPageTable::NotRecursive => {
                                COM1.write_string("InvalidPageTable::NotRecursive\r\n")
                            }
                            InvalidPageTable::NotActive => {
                                COM1.write_string("InvalidPageTable::NotActive\r\n")
                            }
                        }
                        panic!("RecursivePageTable::new: {}", e);
                    }
                };

            let page = Page::containing_address(map_offset(frame.start_address()));
            unsafe {
                match recursive_pt.map_to(
                    page,
                    frame,
                    PageTableFlags::PRESENT | PageTableFlags::WRITABLE,
                    self,
                ) {
                    Ok(s) => {
                        s.flush();
                        Some(page)
                    }
                    Err(e) => match e {
                        MapToError::FrameAllocationFailed => {
                            COM1.write_string("Frame alloc failed\r\n");
                            panic!("Frame alloc failed");
                        }
                        MapToError::ParentEntryHugePage => {
                            COM1.write_string("Parent is huge page\r\n");
                            panic!("Parent is huge page");
                        }
                        MapToError::PageAlreadyMapped(dest) => {
                            if dest.start_address() != frame.start_address() {
                                COM1.write_string("Parent is already mapped\r\n");
                                panic!("Parent is already mapped");
                            }
                            Some(page)
                        }
                    },
                }
            }
        } else {
            None
        }
    }

    pub fn free_frame(&mut self, frame: PhysFrame<Size4KiB>) {
        unsafe {
            self.mark_free(frame);
        }
    }
}

unsafe impl FrameAllocator<Size4KiB> for PageAllocator {
    fn allocate_frame(&mut self) -> Option<PhysFrame<Size4KiB>> {
        let orig_c = self.cursor;

        for i in 0..512 {
            let bitmap_index = (i + orig_c as isize) & 0x1ff;
            let bitmap =
                unsafe { (*self.memory_bitmaps_list.offset(bitmap_index)).as_mut_unchecked() };

            for j in 0..512 {
                let entry = bitmap[j];
                if let Some(index) = unsafe { Self::check_available(entry) } {
                    let frame_index = index | ((j as u64) << 6) | ((bitmap_index as u64) << 15);
                    let frame_start = frame_index << 12;
                    let frame: PhysFrame<Size4KiB> =
                        PhysFrame::containing_address(PhysAddr::new(frame_start));
                    unsafe {
                        self.mark_used(frame);
                    }
                    self.cursor = bitmap_index as usize;
                    return Some(frame);
                }
            }
        }

        None
    }
}

impl FrameDeallocator<Size4KiB> for PageAllocator {
    unsafe fn deallocate_frame(&mut self, frame: PhysFrame<Size4KiB>) {
        self.free_frame(frame);
    }
}

pub fn init() {
    PAGE_ALLOCATOR.lock().bootstrap();
}
