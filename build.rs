use std::fs;

fn main() {
    cc::Build::new()
        .warnings(false)
        .flag("-mcpu=cortex-r4")
        .flag("-march=armv7-r")
        .flag("-mtune=cortex-r4")
        .flag("-marm")
        .flag("-mfpu=vfpv3-d16")
        .file("hal/boardfiles/source/adc.c")
        .file("hal/boardfiles/source/can.c")
        .file("hal/boardfiles/source/crc.c")
        .file("hal/boardfiles/source/dabort.s")
        .file("hal/boardfiles/source/dcc.c")
        .file("hal/boardfiles/source/ecap.c")
        .file("hal/boardfiles/source/emac.c")
        .file("hal/boardfiles/source/eqep.c")
        .file("hal/boardfiles/source/errata_SSWF021_45.c")
        .file("hal/boardfiles/source/esm.c")
        .file("hal/boardfiles/source/etpwm.c")
        .file("hal/boardfiles/source/gio.c")
        .file("hal/boardfiles/source/het.c")
        .file("hal/boardfiles/source/i2c.c")
        .file("hal/boardfiles/source/lin.c")
        .file("hal/boardfiles/source/mdio.c")
        .file("hal/boardfiles/source/mibspi.c")
        .file("hal/boardfiles/source/notification.c")
        .file("hal/boardfiles/source/phy_dp83640.c")
        .file("hal/boardfiles/source/can.c")
        .file("hal/boardfiles/source/pinmux.c")
        .file("hal/boardfiles/source/pom.c")
        .file("hal/boardfiles/source/rti.c")
        .file("hal/boardfiles/source/sci.c")
        .file("hal/boardfiles/source/spi.c")
        .file("hal/boardfiles/source/sys_core.s")
        .file("hal/boardfiles/source/sys_dma.c")
        .file("hal/boardfiles/source/sys_intvecs.s")
        .file("hal/boardfiles/source/sys_main.c")
        .file("hal/boardfiles/source/sys_mpu.s")
        .file("hal/boardfiles/source/sys_pcr.c")
        .file("hal/boardfiles/source/sys_phantom.c")
        .file("hal/boardfiles/source/sys_pmm.c")
        .file("hal/boardfiles/source/sys_pmu.s")
        .file("hal/boardfiles/source/sys_selftest.c")
        .file("hal/boardfiles/source/sys_vim.c")
        .file("hal/boardfiles/source/system.c")
        .include("hal/boardfiles/include")
        .compile("rm46-hal");


    if let Ok(entries) = fs::read_dir("hal/boardfiles/include") {
        for entry in entries {
            let file_name = &entry.expect("Could not parse entry").file_name().to_owned();
            let bindings = bindgen::Builder::default()
                // The input header we would like to generate
                // bindings for.
                .header("hal/boardfiles/include/".to_owned() + file_name.to_str().expect("Could not convert"))
                .clang_arg("--sysroot=/home/gaudium/arm-gnu-toolchain-15.3.rel1-x86_64-arm-none-eabi/arm-none-eabi/")
                // Tell cargo to invalidate the built crate whenever any of the
                // included header files changed.
                .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
                // Finish the builder and generate the bindings.
                .generate()
                // Unwrap the Result and panic on failure.
                .expect("Unable to generate bindings");

            bindings
                .write_to_file("hal/wrapper/hal-sys/".to_owned() + file_name.to_str().expect("could not convert to string").split(".").next().expect("split unsuccessful") + ".rs")
                .expect("Couldn't write bindings!");
        }
    }
    else {
        println!("Read dir failed")
    }
    // TODO: Make this loop and generate one for each file

}
