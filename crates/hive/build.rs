use std::path::{Path, PathBuf};

fn collect_files(dir: &Path, ext: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, ext, out);
        } else if path.extension().is_some_and(|e| e == ext) {
            out.push(path);
        }
    }
}

fn main() {
    let manifest_dir =
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let vendor = manifest_dir.join("..").join("..").join("vendor");
    let nest = vendor.join("nest");
    let trochilus = vendor.join("trochilus");

    let nest_sources = [
        "nest.c",
        "kcp/nest_kcp.c",
        "kcp/ikcp.c",
        "quic/nest_msquic.c",
        "quic/platform/toeplitz.c",
        "quic/core/sliding_window_extremum.c",
        "quic/core/range.c",
        "quic/core/range_array.c",
        "quic/core/range_tiered.c",
        "stack/nest_netfast.c",
        "stack/lib/base.c",
        "stack/lib/hash.c",
        "stack/lib/list.c",
        "stack/lib/rb_tree.c",
        "stack/lib/trie.c",
        "stack/lib/log.c",
        "stack/lib/queue.c",
        "stack/main/ip_metrics.c",
    ];
    let mut nest_build = cc::Build::new();
    nest_build
        .include(nest.join("src"))
        .include(nest.join("src").join("kcp"))
        .include(nest.join("src").join("stack").join("lib"))
        .include(nest.join("src").join("stack").join("main"))
        .flag_if_supported("-std=c11")
        .warnings(false);
    for source in nest_sources {
        nest_build.file(nest.join("src").join(source));
    }
    nest_build.compile("nest");

    let mut cpp_files = vec![trochilus.join("src").join("trochilus.cpp")];
    collect_files(&trochilus.join("src").join("stack"), "cpp", &mut cpp_files);

    let mut trochilus_build = cc::Build::new();
    trochilus_build
        .cpp(true)
        .define("XTCP_STATIC_BUILD", None)
        .include(trochilus.join("src"))
        .include(trochilus.join("src").join("net"))
        .include(trochilus.join("src").join("stack").join("include"))
        .include(trochilus.join("src").join("stack").join("plugins"))
        .flag_if_supported("-std=c++17")
        .warnings(false);
    for file in &cpp_files {
        trochilus_build.file(file);
    }
    trochilus_build.compile("trochilus");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "linux" {
        println!("cargo:rustc-link-lib=pthread");
        println!("cargo:rustc-link-lib=dl");
    }

    println!("cargo:rerun-if-changed=build.rs");
    for path in [nest.join("src"), trochilus.join("src")] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
}
