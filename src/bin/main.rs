#![no_std]
#![no_main]

extern crate alloc;

use esp_hal::{
    delay::Delay,
    gpio::{Io, Level, Output, OutputConfig},
    main,
};

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let peripherals = esp_hal::init(esp_hal::Config::default());

    esp_alloc::heap_allocator!(size: 64 * 1024);

    let _io = Io::new(peripherals.IO_MUX);

    let mut red = Output::new(peripherals.GPIO22, Level::Low, OutputConfig::default());
    let mut yellow = Output::new(peripherals.GPIO23, Level::Low, OutputConfig::default());
    let mut green = Output::new(peripherals.GPIO5, Level::Low, OutputConfig::default());

    let delay = Delay::new();

    loop {
        red.set_high();
        delay.delay_millis(1000u32);
        red.set_low();
        delay.delay_millis(1000u32);

        yellow.set_high();
        delay.delay_millis(1000u32);
        yellow.set_low();
        delay.delay_millis(1000u32);

        green.set_high();
        delay.delay_millis(1000u32);
        green.set_low();
        delay.delay_millis(1000u32);
    }
}
