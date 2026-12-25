// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::in_memory_source_tree::InMemorySourceTree;
use dry4rust::input::error::Error;
use dry4rust::input::source_path::SourcePath;
use dry4rust::parsing::rust::tree_parser::TreeParser;

fn path(text: &str) -> SourcePath {
    SourcePath::new(String::from(text))
}

#[test]
fn handles_parse_errors_gracefully() {
    // Arrange & Act
    let tree = InMemorySourceTree::new().with_file("/p/broken.rs", "fn broken( { }");
    let result = TreeParser::new(&tree).parse_file(&path("/p/broken.rs"), 1, 0);

    // Assert

    assert!(matches!(result, Err(Error::Parse { .. })), "{result:?}");
}

#[test]
fn min_line_count_filters_short_functions() {
    // Arrange & Act
    let code = r"
fn short(x: i32) -> i32 {
x + 1
}

fn longer(x: i32) -> i32 {
let a = x + 1;
let b = a * 2;
let c = b - 3;
let d = c + 4;
a + b + c + d
}
    ";
    let tree = InMemorySourceTree::new().with_file("/p/test.rs", code);
    let parser = TreeParser::new(&tree);
    let file = path("/p/test.rs");

    // With min_line_count=0, both functions should appear
    let units_all = parser.parse_file(&file, 1, 0).unwrap();

    // Assert

    assert!(units_all.len() >= 2);

    // With min_line_count=5, only the longer function should pass
    let units_filtered = parser.parse_file(&file, 1, 5).unwrap();
    assert!(units_filtered.len() < units_all.len());
    for unit in &units_filtered {
        let lines = unit.line_end.saturating_sub(unit.line_start) + 1;
        assert!(lines >= 5, "unit {} has only {lines} lines", unit.name);
    }
}

#[test]
fn parse_file_of_a_missing_file_is_a_read_failure() {
    // Arrange
    let tree = InMemorySourceTree::new();
    let parser = TreeParser::new(&tree);

    // Act
    let result = parser.parse_file(&path("/p/missing.rs"), 1, 0);

    // Assert
    assert!(matches!(result, Err(Error::Read { .. })), "{result:?}");
}

#[test]
fn parse_files_collects_warnings() {
    // Arrange & Act
    let tree = InMemorySourceTree::new()
        .with_file("/p/good.rs", "fn good() { let x = 1; }")
        .with_file("/p/bad.rs", "fn bad( {");
    let (units, warnings) =
        TreeParser::new(&tree).parse_files(&[path("/p/good.rs"), path("/p/bad.rs")], 1, 0);

    // Assert

    assert!(!units.is_empty());
    assert_eq!(warnings.len(), 1);
}
