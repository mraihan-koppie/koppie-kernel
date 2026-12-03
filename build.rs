use std::env;
use std::path::Path;

fn main() {
    let kernel_path = env::var_os(
    "CARGO_BIN_FILE_KOPPIE_KERNEL_koppie-kernel"
)
.expect("Kernel executable not found");

    let out_dir = env::var_os("OUT_DIR").unwrap();

    let image_path = Path::new(&out_dir)
        .join("koppie-kernel-bios.img");

    bootloader::BiosBoot::new(Path::new(&kernel_path))
        .create_disk_image(&image_path)
        .expect("Failed to create BIOS image");
}