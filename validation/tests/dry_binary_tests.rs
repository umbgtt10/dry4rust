// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use predicate::str;
use predicates::prelude::*;
use std::env::consts::EXE_SUFFIX;
use tempfile::TempDir;
use validation::dry_binary::DryBinary;
use validation::fixture::Fixture;
use validation::target_directory::TargetDirectory;

#[test]
fn command_finds_the_built_binary_in_the_target_directory() {
    // Arrange & Act & Assert
    DryBinary::command()
        .arg("--help")
        .assert()
        .success()
        .stdout(str::contains("Usage: cargo-dry4rust"));
}

#[test]
fn command_in_a_fixture_analyses_that_fixture() {
    // Arrange & Act & Assert
    DryBinary::command_in(&Fixture::path("exact_dupes"))
        .arg("stats")
        .assert()
        .success()
        .stdout(str::contains("Exact duplicates: 1 groups (3 code units)"));
}

#[test]
fn command_in_a_root_without_sources_names_that_root() {
    // Arrange
    let tmp = TempDir::new().expect("temp dir");

    // Act & Assert
    DryBinary::command_in(tmp.path())
        .arg("stats")
        .assert()
        .code(2)
        .stderr(str::contains(format!(
            "No source files found in {}",
            tmp.path().display()
        )));
}

#[test]
fn in_target_of_the_workspace_returns_the_binary_cargo_built_there() {
    // Arrange
    let target = TargetDirectory::of_workspace();
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };

    // Act
    let binary = DryBinary::in_target(&target);

    // Assert
    assert_eq!(
        binary,
        target
            .join(profile)
            .join(format!("cargo-dry4rust{EXE_SUFFIX}"))
    );
}

#[test]
#[should_panic(expected = "run `cargo build -p cargo-dry4rust`")]
fn in_target_without_the_binary_names_the_build_to_run() {
    // Arrange
    let tmp = TempDir::new().expect("temp dir");

    // Act & Assert
    let _ = DryBinary::in_target(tmp.path());
}
