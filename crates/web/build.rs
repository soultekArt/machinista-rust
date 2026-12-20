//! Build identity for the web crate.
//!
//! `/__health` reports this id so the browser checks can tell a freshly built preview server from
//! a stale one still listening on the port. It hashes the sources compiled into the server and the
//! wasm client (and the shared vocabulary), because those are what a rebuild changes; `SPEC/html`
//! and `SPEC/assets` are served from disk at request time and do not need a rebuild.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.parent().unwrap().parent().unwrap();

    let mut inputs = vec![
        manifest.join("Cargo.toml"),
        manifest.join("tailwind.css"),
        root.join("Cargo.toml"),
        root.join("crates/shared/Cargo.toml"),
    ];
    collect_dir(&manifest.join("src"), &mut inputs);
    collect_dir(&root.join("crates/shared/src"), &mut inputs);

    // Re-run when any input changes; emit each file so Cargo sees added/removed/edited sources.
    for path in &inputs {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    println!("cargo:rerun-if-changed={}", manifest.join("src").display());
    println!(
        "cargo:rerun-if-changed={}",
        root.join("crates/shared/src").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        manifest.join("build.rs").display()
    );

    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for path in &inputs {
        let relative = path.strip_prefix(root).unwrap_or(path).to_string_lossy();
        for byte in relative.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        let bytes = std::fs::read(path).unwrap_or_default();
        for byte in bytes {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    println!("cargo:rustc-env=WEB_BUILD_ID={hash:016x}");
}

fn collect_dir(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries = Vec::new();
    walk(dir, &mut entries);
    entries.sort();
    for path in entries {
        if path.is_file() {
            out.push(path);
        }
    }
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: BTreeMap<PathBuf, ()> = BTreeMap::new();
    for entry in read.flatten() {
        paths.insert(entry.path(), ());
    }
    for (path, _) in paths {
        if path.is_dir() {
            walk(&path, out);
        } else {
            out.push(path);
        }
    }
}
