// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::in_memory_ignore_store::InMemoryIgnoreStore;
use dry4rust::cli::ignore_command::IgnoreCommand;
use dry4rust::cli::ignored_command::IgnoredCommand;
use dry4rust::input::source_path::SourcePath;

fn root() -> SourcePath {
    SourcePath::new(String::from("/p"))
}

#[test]
fn run_after_ignore_lists_what_was_added() {
    // Arrange
    let store = InMemoryIgnoreStore::new();

    // Act
    IgnoreCommand::new(&store, &root(), "deadbeef12345678", Some("known duplicate"))
        .run()
        .expect("a valid fingerprint is accepted");
    let listed = IgnoredCommand::new(&store, &root())
        .run()
        .expect("listing succeeds")
        .text()
        .to_string();

    // Assert
    assert!(listed.contains("Ignored fingerprints:"), "{listed}");
    assert!(listed.contains("deadbeef12345678"), "{listed}");
    assert!(listed.contains("known duplicate"), "{listed}");
}

#[test]
fn run_over_an_ignore_file_the_store_cannot_read_names_the_file_and_the_reason() {
    // Arrange
    let store = InMemoryIgnoreStore::unreadable("expected `=` at line 1");

    // Act
    let outcome = IgnoredCommand::new(&store, &root()).run();

    // Assert
    let Err(error) = outcome else {
        panic!("an ignore file that cannot be read is not an empty one");
    };
    assert_eq!(
        error.to_string(),
        "ignore file /p/.dry4rust-ignore.toml: expected `=` at line 1"
    );
}

#[test]
fn run_without_an_ignore_file_says_there_is_nothing_ignored() {
    // Arrange
    let store = InMemoryIgnoreStore::new();

    // Act
    let listed = IgnoredCommand::new(&store, &root())
        .run()
        .expect("listing succeeds")
        .text()
        .to_string();

    // Assert
    assert_eq!(listed, "No ignored fingerprints.\n");
}
