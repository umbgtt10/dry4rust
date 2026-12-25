// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::in_memory_baseline_store::InMemoryBaselineStore;
use dry4rust::detection::suppression::baseline_file::BaselineFile;
use dry4rust::detection::suppression::baseline_file_reader::BaselineFileReader;
use dry4rust::input::source_path::SourcePath;

fn path(text: &str) -> SourcePath {
    SourcePath::new(String::from(text))
}

#[test]
fn load_of_a_baseline_from_a_later_format_says_to_re_record_it() {
    // Arrange
    let store = InMemoryBaselineStore::new().with_baseline(
        "/p/dry4rust-baseline.json",
        BaselineFile::new(99, Vec::new()),
    );

    // Act
    let outcome = BaselineFileReader::new(&store).load(&path("/p/dry4rust-baseline.json"));

    // Assert
    let message = outcome
        .expect_err("a format this build does not read is not one it can judge against")
        .to_string();
    assert!(message.contains("written in format 99"), "{message}");
    assert!(message.contains("cargo dry4rust baseline"), "{message}");
}

#[test]
fn load_of_a_baseline_the_store_cannot_read_reports_its_reason() {
    // Arrange
    let store = InMemoryBaselineStore::new().with_unreadable(
        "/p/dry4rust-baseline.json",
        "expected value at line 1 column 3",
    );

    // Act
    let outcome = BaselineFileReader::new(&store).load(&path("/p/dry4rust-baseline.json"));

    // Assert
    assert_eq!(
        outcome
            .expect_err("an unreadable baseline is not an empty one")
            .to_string(),
        "baseline /p/dry4rust-baseline.json: expected value at line 1 column 3"
    );
}

#[test]
fn load_of_a_baseline_the_store_does_not_hold_names_the_command_that_would_record_one() {
    // Arrange
    let store = InMemoryBaselineStore::new();

    // Act
    let outcome = BaselineFileReader::new(&store).load(&path("/p/dry4rust-baseline.json"));

    // Assert
    assert_eq!(
        outcome.expect_err("nothing is there to load").to_string(),
        "baseline /p/dry4rust-baseline.json: no such file; record one with `cargo dry4rust baseline`"
    );
}
