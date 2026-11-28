// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use serde_json::Value;
use serde_json::from_str;
use std::env::var;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

// The directory cargo builds the workspace's binaries into, as cargo itself
// states it. `CARGO_TARGET_TMPDIR` would give it, but cargo sets that only
// while compiling an integration test, and this is a library the tests call;
// the location of the running test binary is cargo's own business, and moved
// in cargo 1.100.
pub struct TargetDirectory;

impl TargetDirectory {
    /// `target_directory` out of what `cargo metadata --format-version 1`
    /// printed.
    #[must_use]
    pub fn from_metadata(metadata: &str) -> PathBuf {
        let document: Value = from_str(metadata).expect("cargo metadata prints JSON");
        let target = document["target_directory"]
            .as_str()
            .expect("cargo metadata names the target directory");
        PathBuf::from(target)
    }

    /// The target directory of the workspace this crate belongs to, asked of
    /// the cargo running the tests -- or of `cargo` on the path, run by hand.
    #[must_use]
    pub fn of_workspace() -> PathBuf {
        let cargo = var("CARGO").unwrap_or_else(|_| String::from("cargo"));
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let output = Command::new(cargo)
            .args([
                "metadata",
                "--format-version",
                "1",
                "--no-deps",
                "--manifest-path",
            ])
            .arg(manifest)
            .output()
            .expect("cargo metadata starts");
        assert!(
            output.status.success(),
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        Self::from_metadata(&String::from_utf8_lossy(&output.stdout))
    }
}
