use std::path::Path;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if std::env::var("PROFILE").as_deref() == Ok("release") {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
        let dist_dir = Path::new(&manifest_dir).join("../../ui/dist");
        let index = dist_dir.join("index.html");
        println!("cargo::rerun-if-changed={}", dist_dir.display());
        println!("cargo::rerun-if-changed={}", index.display());
        if !index.is_file() {
            panic!(
                "ui/dist/index.html is missing ({}); run `pnpm --dir ui build` before a release build",
                index.display()
            );
        }
    }
}
