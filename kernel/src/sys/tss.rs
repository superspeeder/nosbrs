use lazy_static::lazy_static;
use x86_64::structures::tss::TaskStateSegment;

lazy_static!(
    pub static ref TSS: TaskStateSegment = {
        let mut tss = TaskStateSegment::new();
        tss
    };
);