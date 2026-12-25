// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::support::in_memory_config_source::InMemoryConfigSource;
use dry4rust::input::config::Config;
use dry4rust::input::config_reader::ConfigReader;
use dry4rust::input::file_config::FileConfig;
use dry4rust::input::source_path::SourcePath;

fn root() -> SourcePath {
    SourcePath::new(String::from("/p"))
}

#[test]
fn load_over_a_dry4rust_toml_the_source_cannot_read_names_the_file_and_the_reason() {
    // Arrange
    let source = InMemoryConfigSource::new()
        .with_package_metadata(
            "/p/Cargo.toml",
            FileConfig::default().with_min_nodes(Some(15)),
        )
        .with_unreadable("/p/dry4rust.toml", "expected `=` at line 1");

    // Act
    let outcome = ConfigReader::new(&source).load(&root());

    // Assert
    assert_eq!(
        outcome
            .expect_err("a file that is there and cannot be read is not a file that is absent")
            .to_string(),
        "configuration /p/dry4rust.toml: expected `=` at line 1"
    );
}

#[test]
fn load_over_a_manifest_the_source_cannot_read_names_it_and_the_reason() {
    // Arrange
    let source = InMemoryConfigSource::new()
        .with_unreadable(
            "/p/Cargo.toml",
            "invalid type: string \"many\", expected usize",
        )
        .with_file_config(
            "/p/dry4rust.toml",
            FileConfig::default().with_min_nodes(Some(25)),
        );

    // Act
    let outcome = ConfigReader::new(&source).load(&root());

    // Assert
    assert_eq!(
        outcome
            .expect_err("a metadata table the tool cannot read is not an absent one")
            .to_string(),
        "configuration /p/Cargo.toml: invalid type: string \"many\", expected usize"
    );
}

#[test]
fn load_over_a_stated_value_out_of_range_is_rejected() {
    // Arrange
    let source = InMemoryConfigSource::new().with_file_config(
        "/p/dry4rust.toml",
        FileConfig::default().with_max_near_percent(Some(-5.0)),
    );

    // Act
    let outcome = ConfigReader::new(&source).load(&root());

    // Assert
    assert_eq!(
        outcome
            .expect_err("a negative share of lines is not a share")
            .to_string(),
        "max_near_percent must be a percentage between 0.0 and 100.0, got -5"
    );
}

#[test]
fn load_prefers_the_named_file_over_the_package_metadata() {
    // Arrange
    let source = InMemoryConfigSource::new()
        .with_package_metadata(
            "/p/Cargo.toml",
            FileConfig::default()
                .with_min_nodes(Some(15))
                .with_min_lines(Some(4)),
        )
        .with_file_config(
            "/p/dry4rust.toml",
            FileConfig::default().with_min_nodes(Some(25)),
        );

    // Act
    let config = ConfigReader::new(&source)
        .load(&root())
        .expect("every value is in range");

    // Assert
    assert_eq!(config.min_nodes(), 25);
    assert_eq!(
        config.min_lines(),
        4,
        "what the named file leaves alone, the metadata keeps"
    );
}

#[test]
fn load_reads_each_file_beside_the_root_it_was_given() {
    // Arrange
    let source = InMemoryConfigSource::new()
        .with_package_metadata(
            "/elsewhere/Cargo.toml",
            FileConfig::default().with_min_nodes(Some(15)),
        )
        .with_file_config(
            "/elsewhere/dry4rust.toml",
            FileConfig::default().with_min_lines(Some(4)),
        );

    // Act
    let config = ConfigReader::new(&source)
        .load(&root())
        .expect("every value is in range");

    // Assert
    assert_eq!(config.min_nodes(), Config::default().min_nodes());
    assert_eq!(config.min_lines(), Config::default().min_lines());
}

#[test]
fn load_with_no_file_returns_the_defaults_at_the_root_it_was_given() {
    // Arrange
    let source = InMemoryConfigSource::new();

    // Act
    let config = ConfigReader::new(&source)
        .load(&root())
        .expect("nothing stated is always in range");

    // Assert
    assert_eq!(config.min_nodes(), 10);
    assert_eq!(config.root(), &root());
}
