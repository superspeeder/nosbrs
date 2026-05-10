use std::{env::{self, args}, process::{self, Command}};

fn main() {
    let mut qemu = Command::new("qemu-system-x86_64");
    qemu.arg("-drive");
    qemu.arg(format!("format=raw,file={}", env!("BIOS_IMAGE")));
    qemu.arg("-cpu").arg("host").arg("-enable-kvm").arg("-serial").arg("stdio").arg("-m").arg("8G");
    qemu.args(args().skip(1));
    let exit_status = qemu.status().unwrap();
    process::exit(exit_status.code().unwrap_or(-1));
}
