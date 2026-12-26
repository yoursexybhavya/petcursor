use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_OS");
    let target_os = std::env::var("CARGO_CFG_TARGET_OS");
    if target_os.as_deref() == Ok("windows") {
        println!("cargo:rustc-link-lib=winmm");
        println!("cargo:rustc-link-lib=wininet");
        return;
    }
    if target_os.as_deref() != Ok("macos") {
        return;
    }
    println!("cargo:rerun-if-changed=shaders/pet.metal");

    for fw in [
        "Foundation",
        "AppKit",
        "CoreFoundation",
        "CoreGraphics",
        "ApplicationServices",
        "Metal",
        "QuartzCore",
        "AudioToolbox",
        "CoreAudio",
        "IOKit",
    ] {
        println!("cargo:rustc-link-lib=framework={fw}");
    }
    println!("cargo:rustc-link-lib=objc");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let air = out_dir.join("pet.air");
    let metallib = out_dir.join("pet.metallib");

    let status = Command::new("xcrun")
        .args(["-sdk", "macosx", "metal", "-O3", "-c", "shaders/pet.metal", "-o"])
        .arg(&air)
        .status()
        .expect("invoke xcrun metal");
    assert!(status.success(), "metal shader compilation failed");

    let status = Command::new("xcrun")
        .args(["-sdk", "macosx", "metallib"])
        .arg(&air)
        .arg("-o")
        .arg(&metallib)
        .status()
        .expect("invoke xcrun metallib");
    assert!(status.success(), "metallib linking failed");
}
