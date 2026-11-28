// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use std::env::consts::EXE_SUFFIX;
use std::path::PathBuf;
use validation::target_directory::TargetDirectory;

#[test]
fn from_metadata_reads_the_target_directory_cargo_states() {
    // Arrange
    let metadata = r#"{"packages":[],"target_directory":"/work/target","workspace_root":"/work"}"#;

    // Act
    let target = TargetDirectory::from_metadata(metadata);

    // Assert
    assert_eq!(target, PathBuf::from("/work/target"));
}

#[test]
fn of_workspace_holds_the_binary_cargo_built_for_these_tests() {
    // Arrange
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };

    // Act
    let target = TargetDirectory::of_workspace();

    // Assert
    assert!(
        target
            .join(profile)
            .join(format!("cargo-dry4rust{EXE_SUFFIX}"))
            .is_file(),
        "{}",
        target.display()
    );
}
