// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::in_memory_ignore_store::InMemoryIgnoreStore;
use dry4rust::detection::suppression::ignore_file_reader::IgnoreFileReader;
use dry4rust::input::source_path::SourcePath;

fn root() -> SourcePath {
    SourcePath::new(String::from("/project"))
}

#[test]
fn load_over_a_root_with_no_ignore_file_returns_an_empty_one() {
    // Arrange
    let store = InMemoryIgnoreStore::new();

    // Act
    let ignore = IgnoreFileReader::new(&store)
        .load(&root())
        .expect("an absent file is an empty one");

    // Assert
    assert!(
        ignore.ignore().is_empty(),
        "most projects suppress nothing, and that is indistinguishable from a \
         project that has not started"
    );
}

#[test]
fn load_over_a_store_that_cannot_read_it_names_the_file_and_the_reason() {
    // Arrange
    let store = InMemoryIgnoreStore::unreadable("expected `=` at line 1");

    // Act
    let outcome = IgnoreFileReader::new(&store).load(&root());

    // Assert
    assert_eq!(
        outcome
            .expect_err(
                "a file that is there and cannot be read is not an empty one: \
                 every suppression it holds would come back as a finding"
            )
            .to_string(),
        "ignore file /project/.dry4rust-ignore.toml: expected `=` at line 1"
    );
}
