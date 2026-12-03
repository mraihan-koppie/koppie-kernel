
use std::process::Command;

fn main() {
    let image = concat!(
        env!("OUT_DIR"),
        "/koppie-kernel-bios.img"
    );

    println!("Starting Koppie Kernel...");

    let status = Command::new("qemu-system-x86_64")
        .args([
            "-drive",
            &format!("format=raw,file={}", image),
            "-m",
            "256M",
            "-serial",
            "stdio",
        ])
        .status()
        .expect("Failed to start QEMU");

    println!("QEMU exited: {}", status);
}
