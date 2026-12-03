use std::fs;
use std::path::Path;

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set");
    let ui_dir = Path::new(&manifest_dir).join("../../ui");
    let dist_dir = ui_dir.join("dist");
    if dist_dir.is_dir() {
        watch_tree(&dist_dir);
    } else if ui_dir.is_dir() {
        println!("cargo::rerun-if-changed={}", ui_dir.display());
    }
}

fn watch_tree(dir: &Path) {
    println!("cargo::rerun-if-changed={}", dir.display());
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            watch_tree(&path);
        } else {
            println!("cargo::rerun-if-changed={}", path.display());
        }
    }
}
