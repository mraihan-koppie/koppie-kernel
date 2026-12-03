
#![no_std]
#![no_main]

use core::panic::PanicInfo;
use bootloader_api::{
    entry_point,
    BootInfo,
    config::Mapping,
};

pub static BOOTLOADER_CONFIG: bootloader_api::BootloaderConfig =
    {
        let mut config = bootloader_api::BootloaderConfig::new_default();
        config.mappings.framebuffer = Mapping::Dynamic;
        config
    };

entry_point!(kernel_main, config = &BOOTLOADER_CONFIG);

fn kernel_main(boot_info: &'static mut BootInfo) -> ! {
    if let Some(framebuffer) = boot_info.framebuffer.as_mut() {
        let info = framebuffer.info();
        let buffer = framebuffer.buffer_mut();

        let bytes_per_pixel = info.bytes_per_pixel;
        let width = info.width;
        let height = info.height;
        let stride = info.stride;

        for y in 0..height {
            for x in 0..width {
                let offset = (y * stride + x) * bytes_per_pixel;

                buffer[offset] = 30;     // Blue
                buffer[offset + 1] = 30; // Green
                buffer[offset + 2] = 30; // Red
            }
        }
    }

    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
