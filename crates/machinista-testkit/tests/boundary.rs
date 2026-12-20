//! ADR 0010: the native product and the review harness share a workspace, not code.
//!
//! This test is the boundary's guard: a native crate that grows a `web`/`shared` dependency, or a
//! harness crate that grows a `machinista-*` dependency, fails here before it can blur the layers.

use std::fs;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn manifest(crate_name: &str) -> String {
    fs::read_to_string(root().join("crates").join(crate_name).join("Cargo.toml"))
        .unwrap_or_else(|error| panic!("read {crate_name}/Cargo.toml: {error}"))
}

#[test]
fn native_crates_do_not_depend_on_the_review_harness() {
    for crate_name in [
        "machinista-core",
        "machinista-controller",
        "machinista-audio",
        "machinista-seq",
        "machinista-testkit",
        "machinista-app",
        "machinista-web",
    ] {
        let text = manifest(crate_name);
        assert!(
            !text.contains("path = \"../web\"") && !text.contains("path = \"../shared\""),
            "{crate_name} depends on the review harness"
        );
    }
}

#[test]
fn the_review_harness_does_not_depend_on_the_native_product() {
    for crate_name in ["web", "shared"] {
        let text = manifest(crate_name);
        assert!(
            !text.contains("machinista-"),
            "{crate_name} depends on a native crate"
        );
    }
}

#[test]
fn the_workspace_lists_the_product_and_the_harness() {
    let root = fs::read_to_string(root().join("Cargo.toml")).expect("root Cargo.toml");
    for crate_name in [
        "crates/shared",
        "crates/web",
        "crates/machinista-core",
        "crates/machinista-controller",
        "crates/machinista-audio",
        "crates/machinista-seq",
        "crates/machinista-testkit",
        "crates/machinista-app",
        "crates/machinista-web",
    ] {
        assert!(
            root.contains(&format!("\"{crate_name}\"")),
            "workspace is missing {crate_name}"
        );
    }
}
