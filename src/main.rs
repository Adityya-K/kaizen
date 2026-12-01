#![no_std]
#![no_main]

mod hal;
use aarch32_rt::entry;
use panic_halt as _;
use hal::wrapper::halsys::gio::gioInit;

use crate::hal::wrapper::halsys::gio::{gioPORT_t, gioSetBit};

#[entry]
fn main() -> ! {
    let mut port_b = 0xFFF7BC34_u32 as *mut gioPORT_t;

    unsafe{
        gioInit();
    }
    loop {
        unsafe {
            gioSetBit(port_b, 1, 1);
            gioSetBit(port_b, 1, 1);
        }
    }
}
