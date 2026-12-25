// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::common::group;
use dry4rust::detection::groups::duplicate_group::DuplicateGroup;
use dry4rust::parsing::units::code_unit::CodeUnit;

// Every member of the helper's groups spans lines 1 to 9.
#[test]
fn compute_stats_counts_the_lines_of_every_unit_and_of_each_kind_of_group() {
    // Arrange
    let exact = vec![group(1, &["a", "b"])];
    let near = vec![group(2, &["c", "d", "e"])];
    let units: Vec<CodeUnit> = exact
        .iter()
        .chain(near.iter())
        .flat_map(|group| group.members().to_vec())
        .collect();

    // Act
    let stats = DuplicateGroup::compute_stats(&units, &exact, &near);

    // Assert
    assert_eq!(stats.total_lines(), 45);
    assert_eq!(stats.exact_duplicate_lines(), 18);
    assert_eq!(stats.near_duplicate_lines(), 27);
}

#[test]
fn compute_stats_with_sub_records_the_sub_function_group_counts() {
    // Arrange
    let units: Vec<CodeUnit> = Vec::new();
    let none: Vec<DuplicateGroup> = Vec::new();

    // Act
    let stats = DuplicateGroup::compute_stats_with_sub(&units, &none, &none, &none, &none);

    // Assert
    assert_eq!(stats.sub_exact_groups(), 0);
    assert_eq!(stats.sub_near_groups(), 0);
    assert_eq!(stats.total_code_units(), 0);
}

#[test]
fn empty_input_no_groups() {
    // Arrange & Act
    let groups = DuplicateGroup::group_exact_duplicates(&[]);

    // Assert
    assert!(groups.is_empty());
}
