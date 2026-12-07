//! Records which soroban-sdk this build links, so reports can say which host
//! and limits produced their numbers.

use std::{env, fs, path::PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("set by cargo"));
    // The lockfile is at the workspace root, above this crate. A crate built
    // without one (for example from a registry) reports "unknown".
    let lock = manifest
        .ancestors()
        .map(|dir| dir.join("Cargo.lock"))
        .find(|path| path.is_file());
    let version = lock
        .as_ref()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| locked_version(&text, "soroban-sdk"))
        .unwrap_or_else(|| "unknown".into());
    if let Some(path) = &lock {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    println!("cargo:rustc-env=SOROMETER_SOROBAN_SDK_VERSION={version}");
}

fn locked_version(lock: &str, package: &str) -> Option<String> {
    let name = format!("name = \"{package}\"");
    let mut lines = lock.lines();
    lines.find(|line| *line == name)?;
    let version = lines
        .next()?
        .strip_prefix("version = \"")?
        .strip_suffix('"')?;
    Some(version.to_string())
}
