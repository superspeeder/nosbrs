use lazy_static::lazy_static;
use spin::Mutex;
use x86_64::VirtAddr;

///
/// Offset for physical memory mapping (Given mappings we can only map 16384 GiB of physical memory in this space).
///
/// Things like the PCI configuration space will potentially need to be mapped elsewhere
///
const PHYS_START: u64 = 0xFFFF800000000000;

///
/// Starting address of heap
/// Max Heap Size
///
const HEAP_START: VirtAddr = VirtAddr::new(0xFFFF900000000000);
const HEAP_MAX: usize = 0x100000000000;

///
///
///
const VIRTUAL_BLOCK_START: VirtAddr = VirtAddr::new(0xFFFFA00000000000);

pub struct VirtualMemoryAllocator {
    heap_end: VirtAddr,
}

impl Default for VirtualMemoryAllocator {
    fn default() -> Self {
        Self {
            heap_end: HEAP_START,
        }
    }
}

impl VirtualMemoryAllocator {
    // pub fn
}

lazy_static! {
    pub static ref VIRTUAL_ALLOCATOR: Mutex<VirtualMemoryAllocator> =
        Mutex::new(VirtualMemoryAllocator::default());
}
