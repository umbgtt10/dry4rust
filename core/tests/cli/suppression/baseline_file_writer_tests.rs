// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::common::group;
use crate::common::result_with;
use crate::support::in_memory_baseline_store::InMemoryBaselineStore;
use dry4rust::cli::suppression::baseline_constants::FORMAT_VERSION;
use dry4rust::cli::suppression::baseline_file::BaselineFile;
use dry4rust::cli::suppression::baseline_file_writer::BaselineFileWriter;
use dry4rust::source_path::SourcePath;

fn path(text: &str) -> SourcePath {
    SourcePath::new(String::from(text))
}

#[test]
fn save_hands_the_store_the_recording() {
    // Arrange
    let store = InMemoryBaselineStore::new();
    let writer = BaselineFileWriter::new(&store);
    let recorded = BaselineFile::record(&result_with(
        vec![group(0x11, &["a", "b"])],
        vec![],
        vec![],
        vec![],
    ));

    // Act
    writer
        .save(&recorded, &path("/p/dry4rust-baseline.json"))
        .expect("the store takes it");

    // Assert
    let held = store
        .held(&path("/p/dry4rust-baseline.json"))
        .expect("held where it was saved");
    assert_eq!(held.len(), 1);
    assert_eq!(held.version(), FORMAT_VERSION);
}

#[test]
fn save_through_a_store_that_fails_names_a_native_baseline_as_given() {
    // Arrange
    let store = InMemoryBaselineStore::failing("denied");
    let writer = BaselineFileWriter::new(&store);
    let recorded = BaselineFile::new(FORMAT_VERSION, Vec::new());
    let native = SourcePath::native(String::from("C:\\work\\dry4rust-baseline.json"), '\\');

    // Act
    let outcome = writer.save(&recorded, &native);

    // Assert
    assert_eq!(
        outcome.expect_err("the store refused it").to_string(),
        "baseline C:\\work\\dry4rust-baseline.json: denied"
    );
}

#[test]
fn save_through_a_store_that_fails_names_the_baseline() {
    // Arrange
    let store = InMemoryBaselineStore::failing("Not a directory (os error 20)");
    let writer = BaselineFileWriter::new(&store);
    let recorded = BaselineFile::new(FORMAT_VERSION, Vec::new());

    // Act
    let outcome = writer.save(&recorded, &path("/p/blocker/dry4rust-baseline.json"));

    // Assert
    assert_eq!(
        outcome.expect_err("the store refused it").to_string(),
        "baseline /p/blocker/dry4rust-baseline.json: Not a directory (os error 20)"
    );
}
