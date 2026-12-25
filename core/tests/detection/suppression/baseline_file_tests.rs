// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::common::group;
use crate::common::result_with;
use dry4rust::detection::suppression::baseline_constants::DEFAULT_BASELINE_FILE;
use dry4rust::detection::suppression::baseline_constants::FORMAT_VERSION;
use dry4rust::detection::suppression::baseline_file::BaselineFile;
use dry4rust::input::source_path::SourcePath;

fn path(text: &str) -> SourcePath {
    SourcePath::new(String::from(text))
}

#[test]
fn baseline_path_joins_a_relative_name_to_the_analysed_root() {
    // Arrange
    let root = path("/projects/thing");

    // Act
    let path = BaselineFile::baseline_path(&root, Some(&path("ci/dry4rust-baseline.json")));

    // Assert
    assert_eq!(
        path,
        SourcePath::new(String::from("/projects/thing/ci/dry4rust-baseline.json"))
    );
}

#[test]
fn baseline_path_leaves_an_absolute_name_alone() {
    // Arrange -- a drive rather than a leading slash: `join` takes a name
    // that starts at `/` as a whole path too, so a slash would pass this test
    // without reaching the branch it names
    let named = path("C:/projects/recorded.json");

    // Act
    let path = BaselineFile::baseline_path(&path("/projects/thing"), Some(&named));

    // Assert
    assert!(named.is_absolute(), "the arrangement has to be absolute");
    assert_eq!(path, named);
}

#[test]
fn baseline_path_without_a_name_uses_the_family_default() {
    // Arrange & Act
    let path = BaselineFile::baseline_path(&path("/projects/thing"), None);

    // Assert
    assert_eq!(
        path,
        SourcePath::new(String::from("/projects/thing")).join(DEFAULT_BASELINE_FILE)
    );
    assert_eq!(DEFAULT_BASELINE_FILE, "dry4rust-baseline.json");
}

#[test]
fn is_empty_of_a_recording_of_groups_is_false_and_of_none_true() {
    // Arrange
    let recorded = result_with(
        vec![group(0x11, &["a", "b"])],
        Vec::new(),
        Vec::new(),
        Vec::new(),
    )
    .record_baseline();
    let clean = result_with(Vec::new(), Vec::new(), Vec::new(), Vec::new()).record_baseline();

    // Act
    let (recorded_empty, clean_empty) = (recorded.is_empty(), clean.is_empty());

    // Assert
    assert!(!recorded_empty);
    assert!(clean_empty);
}

// A file read in another format keeps the one it states, for the refusal to
// name.
#[test]
fn version_of_a_file_read_in_another_format_is_that_format() {
    // Arrange
    let file = BaselineFile::new(FORMAT_VERSION + 1, Vec::new());

    // Act
    let version = file.version();

    // Assert
    assert_eq!(version, FORMAT_VERSION + 1);
}

#[test]
fn version_of_a_recording_is_the_format_this_build_writes() {
    // Arrange
    let recorded =
        result_with(vec![group(0x11, &["a", "b"])], vec![], vec![], vec![]).record_baseline();

    // Act
    let version = recorded.version();

    // Assert
    assert_eq!(version, FORMAT_VERSION);
}
