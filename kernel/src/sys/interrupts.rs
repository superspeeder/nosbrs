use lazy_static::lazy_static;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode};
use crate::drivers::serial::COM1;

extern "x86-interrupt" fn divide_exception_handler(_isr: InterruptStackFrame) {
    panic!("#DE");
    loop {}
}

extern "x86-interrupt" fn debug_exception_handler(_isr: InterruptStackFrame) {
    panic!("#DB");
    loop {}
}

extern "x86-interrupt" fn nmi_handler(_isr: InterruptStackFrame) {
    panic!("NMI");
    loop {}
}

extern "x86-interrupt" fn breakpoint_handler(_isr: InterruptStackFrame) {
    panic!("#BP");
    loop {}
}

extern "x86-interrupt" fn overflow_exception_handler(_isr: InterruptStackFrame) {
    panic!("#OF");
    loop {}
}

extern "x86-interrupt" fn bound_range_exceeded_handler(_isr: InterruptStackFrame) {
    panic!("#BR");
    loop {}
}

extern "x86-interrupt" fn invalid_opcode_handler(_isr: InterruptStackFrame) {
    panic!("#UD");
    loop {}
}

extern "x86-interrupt" fn device_not_available_handler(_isr: InterruptStackFrame) {
    panic!("#NM");
    loop {}
}

extern "x86-interrupt" fn double_fault_handler(_isr: InterruptStackFrame, error_code: u64) -> ! {
    panic!("#DF");
    loop {}
}

extern "x86-interrupt" fn invalid_tss_handler(_isr: InterruptStackFrame, error_code: u64) {
    panic!("#TS");
    loop {}
}

extern "x86-interrupt" fn segment_not_present_handler(_isr: InterruptStackFrame, error_code: u64) {
    panic!("#NP");
    loop {}
}

extern "x86-interrupt" fn stack_segment_fault_handler(_isr: InterruptStackFrame, error_code: u64) {
    panic!("#SS");
    loop {}
}

extern "x86-interrupt" fn general_protection_fault_handler(_isr: InterruptStackFrame, error_code: u64) {
    panic!("#GP");
    loop {}
}

extern "x86-interrupt" fn page_fault_handler(_isr: InterruptStackFrame, error_code: PageFaultErrorCode) {
    COM1.write_string("Page fault: 0x");
    COM1.write_hex(error_code.bits());
    COM1.write_string("\r\n");
    panic!("#PF");
    loop {}
}

extern "x86-interrupt" fn x87_fpu_error_handler(_isr: InterruptStackFrame) {
    panic!("#MF");
    loop {}
}

extern "x86-interrupt" fn alignment_check_handler(_isr: InterruptStackFrame, error_code: u64) {
    panic!("#AC");
    loop {}
}

extern "x86-interrupt" fn machine_check_handler(_isr: InterruptStackFrame) -> ! {
    panic!("#MC");
    loop {}
}

extern "x86-interrupt" fn simd_fp_exception_handler(_isr: InterruptStackFrame) {
    panic!("#XM");
    loop {}
}

extern "x86-interrupt" fn virtualization_exception_handler(_isr: InterruptStackFrame) {
    panic!("#VE");
    loop {}
}

extern "x86-interrupt" fn control_protection_exception_handler(_isr: InterruptStackFrame, error_code: u64) {
    panic!("#CP");
    loop {}
}

lazy_static!(
    static ref IDT: InterruptDescriptorTable = {
        let mut idt = InterruptDescriptorTable::new();
        idt.divide_error.set_handler_fn(divide_exception_handler);
        idt.debug.set_handler_fn(debug_exception_handler);
        idt.non_maskable_interrupt.set_handler_fn(nmi_handler);
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        idt.overflow.set_handler_fn(overflow_exception_handler);
        idt.bound_range_exceeded.set_handler_fn(bound_range_exceeded_handler);
        idt.invalid_opcode.set_handler_fn(invalid_opcode_handler);
        idt.device_not_available.set_handler_fn(device_not_available_handler);
        idt.double_fault.set_handler_fn(double_fault_handler);
        idt.invalid_tss.set_handler_fn(invalid_tss_handler);
        idt.segment_not_present.set_handler_fn(segment_not_present_handler);
        idt.stack_segment_fault.set_handler_fn(stack_segment_fault_handler);
        idt.general_protection_fault.set_handler_fn(general_protection_fault_handler);
        idt.page_fault.set_handler_fn(page_fault_handler);
        idt.x87_floating_point.set_handler_fn(x87_fpu_error_handler);
        idt.alignment_check.set_handler_fn(alignment_check_handler);
        idt.machine_check.set_handler_fn(machine_check_handler);
        idt.simd_floating_point.set_handler_fn(simd_fp_exception_handler);
        idt.virtualization.set_handler_fn(virtualization_exception_handler);
        idt.cp_protection_exception.set_handler_fn(control_protection_exception_handler);

        idt
    };
);

pub fn init() {
    IDT.load();
}