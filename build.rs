use std::{path::Path, process::Command};

fn main() {
    // Turn icon.png into icon.nwi
    println!("cargo:rerun-if-changed=src/icon.png");
    let output = Command::new("nwlink.cmd")
        .args(["png-nwi", "src/icon.png", "target/icon.nwi"])
        .output()
        .expect("Failure to launch process");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Turn tiles.png into tiles.ppm
    println!("cargo:rerun-if-changed=src/assets/tiles.png");
    let asset_dir = format!("{}/src/assets/", env!("CARGO_MANIFEST_DIR"));

    let output = Command::new("magick.exe")
        .args(["convert", "tiles.png", "./generated/tiles.ppm"])
        .current_dir(Path::new(&asset_dir))
        .output()
        .expect("Failure to launch process");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    )
}
