use std::fs;

fn main() {
    cc::Build::new()
        .warnings(false)
        .flag("-mcpu=cortex-r4")
        .flag("-march=armv7-r")
        .flag("-mtune=cortex-r4")
        .flag("-marm")
        .flag("-mfpu=vfpv3-d16")
        .file("src/hal/boardfiles/source/adc.c")
        .file("src/hal/boardfiles/source/can.c")
        .file("src/hal/boardfiles/source/crc.c")
        .file("src/hal/boardfiles/source/dabort.s")
        .file("src/hal/boardfiles/source/dcc.c")
        .file("src/hal/boardfiles/source/ecap.c")
        .file("src/hal/boardfiles/source/emac.c")
        .file("src/hal/boardfiles/source/eqep.c")
        .file("src/hal/boardfiles/source/errata_SSWF021_45.c")
        .file("src/hal/boardfiles/source/esm.c")
        .file("src/hal/boardfiles/source/etpwm.c")
        .file("src/hal/boardfiles/source/gio.c")
        .file("src/hal/boardfiles/source/het.c")
        .file("src/hal/boardfiles/source/i2c.c")
        .file("src/hal/boardfiles/source/lin.c")
        .file("src/hal/boardfiles/source/mdio.c")
        .file("src/hal/boardfiles/source/mibspi.c")
        .file("src/hal/boardfiles/source/notification.c")
        .file("src/hal/boardfiles/source/phy_dp83640.c")
        .file("src/hal/boardfiles/source/can.c")
        .file("src/hal/boardfiles/source/pinmux.c")
        .file("src/hal/boardfiles/source/pom.c")
        .file("src/hal/boardfiles/source/rti.c")
        .file("src/hal/boardfiles/source/sci.c")
        .file("src/hal/boardfiles/source/spi.c")
        .file("src/hal/boardfiles/source/sys_core.s")
        .file("src/hal/boardfiles/source/sys_dma.c")
        .file("src/hal/boardfiles/source/sys_intvecs.s")
        .file("src/hal/boardfiles/source/sys_main.c")
        .file("src/hal/boardfiles/source/sys_mpu.s")
        .file("src/hal/boardfiles/source/sys_pcr.c")
        .file("src/hal/boardfiles/source/sys_phantom.c")
        .file("src/hal/boardfiles/source/sys_pmm.c")
        .file("src/hal/boardfiles/source/sys_pmu.s")
        .file("src/hal/boardfiles/source/sys_selftest.c")
        .file("src/hal/boardfiles/source/sys_vim.c")
        .file("src/hal/boardfiles/source/system.c")
        .include("src/hal/boardfiles/include")
        .compile("rm46-hal");


    if let Ok(entries) = fs::read_dir("src/hal/boardfiles/include") {
        for entry in entries {
            let file_name = &entry.expect("Could not parse entry").file_name().to_owned();
            let bindings = bindgen::Builder::default()
                // The input header we would like to generate
                // bindings for.
                .header("src/hal/boardfiles/include/".to_owned() + file_name.to_str().expect("Could not convert"))
                .use_core()
                .clang_arg("--sysroot=/home/gaudium/arm-gnu-toolchain-15.3.rel1-x86_64-arm-none-eabi/arm-none-eabi/")
                // Tell cargo to invalidate the built crate whenever any of the
                // included header files changed.
                .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
                // Finish the builder and generate the bindings.
                .generate()
                // Unwrap the Result and panic on failure.
                .expect("Unable to generate bindings");

            bindings
                .write_to_file("src/hal/wrapper/halsys/".to_owned() + file_name.to_str().expect("could not convert to string").split(".").next().expect("split unsuccessful") + ".rs")
                .expect("Couldn't write bindings!");
        }
    }
    else {
        println!("Read dir failed")
    }
    // TODO: Make this loop and generate one for each file

}
