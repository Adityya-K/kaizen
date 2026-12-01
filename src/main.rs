#![no_std]
#![no_main]

mod hal;
use cortex_m_rt::entry;
use panic_halt as _;
use hal::wrapper::halsys::gio::gioInit;

#[entry]
fn main() -> ! {
    unsafe{
        gioInit();
    }
    loop {
        
    }
}
