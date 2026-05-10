use alloc::vec::Vec;
use x86_64::{PhysAddr, VirtAddr};

///
/// Plan for structure
///
/// Map all heap memory based on a known point (pick a starting point, start mapping from there).
///
/// In the future, we can look at storing some information about how nonconcurrent the heap is and
/// try to mitigate that.
///
/// Also, this program should try to reorder heap memory when possible.
/// It will be important to memory mapping tools that we keep track of "movable" allocations and
/// occasionally defragment/compress memory by moving and remapping.
///
/// Might also be useful to look at some kind of process-specific heap areas when getting to ring 3.
///
/// For now, we can just ignore giving back heap ranges, implement a buddy allocator on top of the
/// heap.
///
///
/// Also,
/// TODO: Implement physical location hinting in page allocation (so I can attempt to allocate a
///       frame which follows the last frame in the heap before trying to allocate other frames to avoid
///       needing to later reorder the mappings and move memory).
///

///
/// Design Plan
///
///
///
///

struct BuddyAllocator {
    start_addr: PhysAddr,
    end_addr: PhysAddr,
    num_levels: u8,
    block_size: u16,
    free_lists: Vec<Vec<u32>>,
}

impl BuddyAllocator {
    fn max_size(&self) -> usize {
        (self.block_size as usize) << (self.num_levels as usize)
    }

    fn new(start_addr: PhysAddr, end_addr: PhysAddr, block_size: u16) -> Self {
        let mut num_levels: u8 = 0;
        while ((block_size as u64) << num_levels as u64) < end_addr.as_u64() - start_addr.as_u64() {
            num_levels += 1;
        }

        let mut free_lists: Vec<Vec<u32>> = Vec::with_capacity((num_levels + 1) as usize);

        for _ in 0..(num_levels + 1) {
            free_lists.push(Vec::with_capacity(4));
        }

        free_lists[0].push(0);

        Self {
            start_addr,
            end_addr,
            num_levels,
            block_size,
            free_lists,
        }
    }
}

pub struct KernelAllocator {}
