// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use dry4rust::input::analysis_config::AnalysisConfig;
use dry4rust::input::config::Config;
use dry4rust::input::threshold::Threshold;

#[test]
fn analysis_config_carries_only_the_two_floors_a_parser_needs() {
    // Arrange
    let config = Config::default()
        .with_min_nodes(7)
        .with_min_lines(3)
        .with_sub_function(true)
        .with_exclude_tests(true);

    // Act
    let analysis = config.analysis_config();

    // Assert
    assert_eq!(
        analysis,
        AnalysisConfig {
            min_nodes: 7,
            min_lines: 3
        },
        "a backend turns source into code units; nothing else in Config is its \
         business"
    );
}

#[test]
fn default_returns_the_documented_thresholds() {
    // Arrange & Act
    let config = Config::default();

    // Assert
    assert_eq!(config.min_nodes(), 10);
    assert!((config.similarity_threshold().as_fraction() - 0.9).abs() < f64::EPSILON);
    assert!(config.exclude().is_empty());
    assert!(!config.exclude_tests());
    assert!(!config.sub_function());
}

#[test]
fn with_max_exact_duplicates_sets_the_exact_ceiling() {
    // Arrange
    let config = Config::default();

    // Act
    let config = config.with_max_exact_duplicates(Some(3));

    // Assert
    assert_eq!(config.max_exact_duplicates(), Some(3));
}

#[test]
fn with_max_exact_percent_sets_the_exact_percentage_ceiling() {
    // Arrange
    let ceiling = Threshold::percent("max_exact_percent", 5.0).expect("the ceiling is in range");

    // Act
    let config = Config::default().with_max_exact_percent(Some(ceiling));

    // Assert
    assert_eq!(config.max_exact_percent(), Some(ceiling));
}

#[test]
fn with_max_near_duplicates_sets_the_near_ceiling() {
    // Arrange
    let config = Config::default();

    // Act
    let config = config.with_max_near_duplicates(Some(4));

    // Assert
    assert_eq!(config.max_near_duplicates(), Some(4));
}

#[test]
fn with_max_near_percent_sets_the_near_percentage_ceiling() {
    // Arrange
    let ceiling = Threshold::percent("max_near_percent", 7.5).expect("the ceiling is in range");

    // Act
    let config = Config::default().with_max_near_percent(Some(ceiling));

    // Assert
    assert_eq!(config.max_near_percent(), Some(ceiling));
}

#[test]
fn with_similarity_threshold_sets_the_threshold_near_duplicates_meet() {
    // Arrange
    let threshold =
        Threshold::fraction("similarity_threshold", 0.8).expect("the threshold is in range");

    // Act
    let config = Config::default().with_similarity_threshold(threshold);

    // Assert
    assert_eq!(config.similarity_threshold(), threshold);
}
