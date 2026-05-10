use crate::sys::tss::TSS;
use lazy_static::lazy_static;
use x86_64::registers::segmentation::{Segment, CS, SS};
use x86_64::structures::gdt::{Descriptor, GlobalDescriptorTable, SegmentSelector};

pub struct GdtInfo {
    pub gdt: GlobalDescriptorTable,
    pub kernel_cs: SegmentSelector,
    pub kernel_ds: SegmentSelector,
    pub user_cs: SegmentSelector,
    pub user_ds: SegmentSelector,
    pub tss: SegmentSelector,
}

lazy_static! {
    pub static ref GDT: GdtInfo = {
        let mut gdt = GlobalDescriptorTable::new();
        let kernel_cs = gdt.append(Descriptor::kernel_code_segment());
        let kernel_ds = gdt.append(Descriptor::kernel_data_segment());
        let user_cs = gdt.append(Descriptor::user_code_segment());
        let user_ds = gdt.append(Descriptor::user_data_segment());
        let tss = gdt.append(Descriptor::tss_segment(&TSS));
        GdtInfo {
            gdt,
            kernel_cs,
            kernel_ds,
            user_cs,
            user_ds,
            tss,
        }
    };
}

pub fn init() {
    unsafe {
        GDT.gdt.load();
        CS::set_reg(GDT.kernel_cs);
        SS::set_reg(GDT.kernel_ds);
    }
}
