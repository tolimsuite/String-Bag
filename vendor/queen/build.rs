use std::path::PathBuf;

fn main() {
    let manifest_dir =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let kcp_dir = manifest_dir.join("..").join("nest").join("src").join("kcp");

    let mut build = cc::Build::new();
    build
        .include(&kcp_dir)
        .file(kcp_dir.join("ikcp.c"))
        .flag_if_supported("-std=c11")
        .warnings(false);
    build.compile("queen_kcp");

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", kcp_dir.display());
}
