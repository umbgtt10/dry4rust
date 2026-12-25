// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::in_memory_ignore_store::InMemoryIgnoreStore;
use dry4rust::detection::suppression::ignore_file::IgnoreFile;
use dry4rust::detection::suppression::ignore_file_reader::IgnoreFileReader;
use dry4rust::detection::suppression::ignore_file_writer::IgnoreFileWriter;
use dry4rust::input::source_path::SourcePath;
use dry4rust::input::storage_failure::StorageFailure;
use dry4rust::parsing::node::fingerprint::Fingerprint;
use dry4rust::parsing::node::literal_kind::LiteralKind;
use dry4rust::parsing::node::node_kind::NodeKind;
use dry4rust::parsing::node::normalized_node::NormalizedNode;

fn root() -> SourcePath {
    SourcePath::new(String::from("/project"))
}

fn suppressing(fingerprint: Fingerprint, reason: Option<&str>) -> IgnoreFile {
    IgnoreFile::default().with_ignored(&fingerprint, reason.map(ToOwned::to_owned), vec![])
}

fn test_fingerprint() -> Fingerprint {
    Fingerprint::from_node(&NormalizedNode::leaf(NodeKind::Literal(LiteralKind::Int)))
}

#[test]
fn remove_from_a_root_with_no_ignore_file_is_not_an_error() {
    // Arrange
    let store = InMemoryIgnoreStore::new();
    let writer = IgnoreFileWriter::new(&store);

    // Act
    let outcome = writer.remove_from(&root());

    // Assert
    assert!(
        outcome.is_ok(),
        "taking away what was never there is the state the caller asked for"
    );
}

#[test]
fn remove_from_a_store_that_cannot_remove_it_reports_why() {
    // Arrange
    let store = InMemoryIgnoreStore::failing("Permission denied (os error 13)");
    let writer = IgnoreFileWriter::new(&store);

    // Act
    let outcome = writer.remove_from(&root());

    // Assert
    assert_eq!(
        outcome,
        Err(StorageFailure::Failed(String::from(
            "Permission denied (os error 13)"
        )))
    );
}

#[test]
fn save_of_a_file_with_entries_hands_it_to_the_store() {
    // Arrange
    let store = InMemoryIgnoreStore::new();
    let writer = IgnoreFileWriter::new(&store);
    let fp = test_fingerprint();

    // Act
    writer
        .save(&suppressing(fp, Some("kept")), &root())
        .expect("the store takes it");

    // Assert
    let held = store
        .held(&IgnoreFile::path_in(&root()))
        .expect("held beside the root");
    assert_eq!(held.ignore().len(), 1);
    assert_eq!(held.ignore()[0].reason.as_deref(), Some("kept"));
}

#[test]
fn save_of_an_emptied_file_asks_the_store_to_take_it_away() {
    // Arrange
    let store = InMemoryIgnoreStore::new();
    let writer = IgnoreFileWriter::new(&store);
    let fp = test_fingerprint();
    writer
        .save(&suppressing(fp, None), &root())
        .expect("the first save writes it");
    let (emptied, _) = IgnoreFileReader::new(&store)
        .load(&root())
        .expect("the file just saved reads")
        .without(&fp.to_hex());

    // Act
    writer
        .save(&emptied, &root())
        .expect("saving nothing succeeds");

    // Assert
    assert!(!store.holds(&IgnoreFile::path_in(&root())));
}
