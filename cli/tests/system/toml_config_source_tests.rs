// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::common::source_path;
use dry4rust::input::config::Config;
use dry4rust::input::config_reader::ConfigReader;
use dry4rust::input::source_path::SourcePath;
use dry4rust::input::threshold::Threshold;
use dry4rust_cli::system::toml_config_source::TomlConfigSource;
use std::fs;
use tempfile::TempDir;
use toml::Table;
use toml::from_str;

#[test]
fn config_with_exclude_tests() {
    // Arrange & Act
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("dry4rust.toml"),
        r"
        exclude_tests = true
        ",
    )
    .unwrap();
    let config = ConfigReader::new(&TomlConfigSource::new())
        .load(&source_path(tmp.path()))
        .expect("every value is in range");

    // Assert
    assert!(config.exclude_tests());
}

#[test]
fn config_with_min_lines() {
    // Arrange & Act
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("dry4rust.toml"),
        r"
        min_lines = 5
        ",
    )
    .unwrap();
    let config = ConfigReader::new(&TomlConfigSource::new())
        .load(&source_path(tmp.path()))
        .expect("every value is in range");

    // Assert
    assert_eq!(config.min_lines(), 5);
}

#[test]
fn config_with_percentage_thresholds() {
    // Arrange & Act
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("dry4rust.toml"),
        r"
        max_exact_percent = 5.0
        max_near_percent = 10.5
        ",
    )
    .unwrap();
    let config = ConfigReader::new(&TomlConfigSource::new())
        .load(&source_path(tmp.path()))
        .expect("every value is in range");

    // Assert
    assert_eq!(
        config.max_exact_percent().map(Threshold::as_percent),
        Some(5.0)
    );
    assert_eq!(
        config.max_near_percent().map(Threshold::as_percent),
        Some(10.5)
    );
}

#[test]
fn config_with_thresholds() {
    // Arrange & Act
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("dry4rust.toml"),
        r"
        max_exact_duplicates = 0
        max_near_duplicates = 5
        ",
    )
    .unwrap();
    let config = ConfigReader::new(&TomlConfigSource::new())
        .load(&source_path(tmp.path()))
        .expect("every value is in range");

    // Assert
    assert_eq!(config.max_exact_duplicates(), Some(0));
    assert_eq!(config.max_near_duplicates(), Some(5));
}

#[test]
fn dry4rust_toml_overrides_cargo_toml() {
    // Arrange & Act
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("Cargo.toml"),
        r#"
        [package]
        name = "test"
        version = "0.1.0"
        edition = "2021"

        [package.metadata.dry4rust]
        min_nodes = 15
        "#,
    )
    .unwrap();
    fs::write(
        tmp.path().join("dry4rust.toml"),
        r"
        min_nodes = 25
        ",
    )
    .unwrap();
    let config = ConfigReader::new(&TomlConfigSource::new())
        .load(&source_path(tmp.path()))
        .expect("every value is in range");

    // Assert
    assert_eq!(config.min_nodes(), 25);
}

#[test]
fn file_config_reads_every_key_a_file_can_state() {
    // Arrange
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("dry4rust.toml"),
        r#"
        min_nodes = 30
        similarity_threshold = 0.8
        exclude = ["vendor"]
        max_exact_duplicates = 1
        max_near_duplicates = 2
        max_exact_percent = 3.0
        max_near_percent = 4.0
        min_lines = 5
        exclude_tests = true
        sub_function = true
        min_sub_nodes = 6
        baseline = "ci/b.json"
        "#,
    )
    .unwrap();

    // Act
    let config = ConfigReader::new(&TomlConfigSource::new())
        .load(&source_path(tmp.path()))
        .expect("every value is in range");

    // Assert
    assert_eq!(config.min_nodes(), 30);
    assert!((config.similarity_threshold().as_fraction() - 0.8).abs() < f64::EPSILON);
    assert_eq!(config.exclude(), vec![String::from("vendor")]);
    assert_eq!(config.max_exact_duplicates(), Some(1));
    assert_eq!(config.max_near_duplicates(), Some(2));
    assert_eq!(
        config.max_exact_percent().map(Threshold::as_percent),
        Some(3.0)
    );
    assert_eq!(
        config.max_near_percent().map(Threshold::as_percent),
        Some(4.0)
    );
    assert_eq!(config.min_lines(), 5);
    assert!(config.exclude_tests());
    assert!(config.sub_function());
    assert_eq!(config.min_sub_nodes(), 6);
    assert_eq!(
        config.baseline(),
        Some(&SourcePath::new(String::from("ci/b.json")))
    );
}

#[test]
fn load_from_cargo_toml_metadata() {
    // Arrange & Act
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("Cargo.toml"),
        r#"
        [package]
        name = "test"
        version = "0.1.0"
        edition = "2021"

        [package.metadata.dry4rust]
        min_nodes = 15
        similarity_threshold = 0.75
        "#,
    )
    .unwrap();
    let config = ConfigReader::new(&TomlConfigSource::new())
        .load(&source_path(tmp.path()))
        .expect("every value is in range");

    // Assert
    assert_eq!(config.min_nodes(), 15);
    assert!((config.similarity_threshold().as_fraction() - 0.75).abs() < f64::EPSILON);
}

#[test]
fn load_from_dry4rust_toml() {
    // Arrange & Act
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("dry4rust.toml"),
        r#"
        min_nodes = 20
        similarity_threshold = 0.9
        exclude = ["tests"]
        "#,
    )
    .unwrap();
    let config = ConfigReader::new(&TomlConfigSource::new())
        .load(&source_path(tmp.path()))
        .expect("every value is in range");

    // Assert
    assert_eq!(config.min_nodes(), 20);
    assert!((config.similarity_threshold().as_fraction() - 0.9).abs() < f64::EPSILON);
    assert_eq!(config.exclude(), vec!["tests".to_string()]);
}

#[test]
fn load_no_config_files() {
    // Arrange & Act
    let tmp = TempDir::new().unwrap();
    let config = ConfigReader::new(&TomlConfigSource::new())
        .load(&source_path(tmp.path()))
        .expect("every value is in range");

    // Assert
    assert_eq!(config.min_nodes(), 10); // default
}

#[test]
fn load_over_a_dry4rust_toml_it_cannot_read_names_the_file() {
    // Arrange
    let tmp = TempDir::new().unwrap();
    fs::create_dir(tmp.path().join("dry4rust.toml")).unwrap();
    let file = source_path(tmp.path()).join("dry4rust.toml");

    // Act
    let outcome = ConfigReader::new(&TomlConfigSource::new()).load(&source_path(tmp.path()));

    // Assert
    let message = outcome
        .expect_err("a file that is there and cannot be read is not a file that is absent")
        .to_string();
    assert!(
        message.starts_with(&format!("configuration {file}: ")),
        "{message}"
    );
}

#[test]
fn load_over_a_manifest_that_is_not_toml_names_it_and_what_the_parser_said() {
    // Arrange
    let tmp = TempDir::new().unwrap();
    let content = "[package\nname = \"broken\"\n";
    fs::write(tmp.path().join("Cargo.toml"), content).unwrap();
    let manifest = source_path(tmp.path()).join("Cargo.toml");
    let reason = from_str::<Table>(content)
        .expect_err("the manifest does not parse")
        .to_string();

    // Act
    let outcome = ConfigReader::new(&TomlConfigSource::new()).load(&source_path(tmp.path()));

    // Assert
    assert_eq!(
        outcome
            .expect_err("a manifest the tool cannot parse may hold the metadata table")
            .to_string(),
        format!("configuration {manifest}: {reason}")
    );
}

#[test]
fn load_over_a_negative_percentage_ceiling_is_rejected() {
    // Arrange
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("dry4rust.toml"),
        "max_near_percent = -5.0\n",
    )
    .unwrap();

    // Act
    let outcome = ConfigReader::new(&TomlConfigSource::new()).load(&source_path(tmp.path()));

    // Assert
    let message = outcome
        .expect_err("a negative share of lines is not a share")
        .to_string();
    assert_eq!(
        message,
        "max_near_percent must be a percentage between 0.0 and 100.0, got -5"
    );
}

#[test]
fn load_over_a_similarity_threshold_above_one_names_the_field_and_the_value() {
    // Arrange
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("dry4rust.toml"),
        "similarity_threshold = 5.0\n",
    )
    .unwrap();

    // Act
    let outcome = ConfigReader::new(&TomlConfigSource::new()).load(&source_path(tmp.path()));

    // Assert
    let message = outcome
        .expect_err("no pair can score five, so the run would find nothing and say nothing")
        .to_string();
    assert_eq!(
        message,
        "similarity_threshold must be a fraction between 0.0 and 1.0, got 5"
    );
}

#[test]
fn load_over_an_unparseable_file_names_the_file_and_what_the_parser_said() {
    // Arrange
    let tmp = TempDir::new().unwrap();
    let content = "this is not toml = = =\n";
    fs::write(tmp.path().join("dry4rust.toml"), content).unwrap();
    let file = source_path(tmp.path()).join("dry4rust.toml");
    let reason = from_str::<Table>(content)
        .expect_err("the file does not parse")
        .to_string();

    // Act
    let outcome = ConfigReader::new(&TomlConfigSource::new()).load(&source_path(tmp.path()));

    // Assert
    assert_eq!(
        outcome
            .expect_err(
                "a file the tool cannot parse is not a file that is absent: passing it \
                 over drops every limit and exclusion it states, without a word"
            )
            .to_string(),
        format!("configuration {file}: {reason}")
    );
}

#[test]
fn load_over_package_metadata_of_the_wrong_type_names_the_manifest() {
    // Arrange
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("Cargo.toml"),
        "[package]\nname = \"typed\"\nversion = \"0.1.0\"\n\n\
         [package.metadata.dry4rust]\nmin_nodes = \"many\"\n",
    )
    .unwrap();
    let manifest = source_path(tmp.path()).join("Cargo.toml");

    // Act
    let outcome = ConfigReader::new(&TomlConfigSource::new()).load(&source_path(tmp.path()));

    // Assert
    let message = outcome
        .expect_err("a table the tool cannot read as configuration is not an absent one")
        .to_string();
    assert!(
        message.starts_with(&format!("configuration {manifest}: ")),
        "{message}"
    );
    assert!(message.contains("\"many\""), "{message}");
    assert!(message.contains("min_nodes"), "{message}");
}

#[test]
fn package_metadata_of_a_manifest_without_the_table_states_nothing() {
    // Arrange
    let tmp = TempDir::new().unwrap();
    fs::write(
        tmp.path().join("Cargo.toml"),
        "[package]\nname = \"plain\"\nversion = \"0.1.0\"\n",
    )
    .unwrap();

    // Act
    let config = ConfigReader::new(&TomlConfigSource::new())
        .load(&source_path(tmp.path()))
        .expect("nothing stated is always in range");

    // Assert
    assert_eq!(config.min_nodes(), Config::default().min_nodes());
}
