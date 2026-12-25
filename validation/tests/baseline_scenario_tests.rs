// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use dry4rust::cli::baseline_command::BaselineCommand;
use dry4rust::detection::suppression::baseline_constants::FORMAT_VERSION;
use dry4rust::detection::suppression::baseline_file_reader::BaselineFileReader;
use dry4rust::detection::suppression::baseline_file_writer::BaselineFileWriter;
use dry4rust::detection::suppression::baseline_kind::BaselineKind;
use dry4rust::input::config::Config;
use predicate::str;
use predicates::prelude::*;
use std::fs;
use tempfile::TempDir;
use validation::baseline_scenario::BaselineScenario;
use validation::dry_binary::DryBinary;
use validation::duplicate_group_fixture::DuplicateGroupFixture;
use validation::fixture::Fixture;

#[test]
fn admits_a_group_some_entry_recorded() {
    // Arrange
    let (_, result) = Fixture::analysed("exact_dupes");
    let recorded = result.record_baseline();
    let already_there = result.exact_groups()[0].clone();

    // Act
    let admitted = recorded.admits(BaselineKind::Exact, &already_there);

    // Assert
    assert!(admitted);
}

#[test]
fn admits_nothing_a_group_it_never_saw() {
    // Arrange
    let (_, result) = Fixture::analysed("exact_dupes");
    let recorded = result.record_baseline();

    // Act
    let admitted = recorded.admits(
        BaselineKind::Exact,
        &DuplicateGroupFixture::of(0xdead_beef, &["new", "copy"]),
    );

    // Assert
    assert!(!admitted);
}

#[test]
fn baseline_reads_its_path_from_dry4rust_toml() {
    // Arrange
    let tmp = TempDir::new().expect("temp dir");
    Fixture::duplicated_crate_in(&tmp);
    fs::write(
        tmp.path().join("dry4rust.toml"),
        "baseline = \"ci/recorded.json\"\n",
    )
    .expect("write the config");
    let root = tmp.path().to_str().expect("utf-8 path");

    // Act
    BaselineScenario::command_in(root)
        .args(["baseline"])
        .assert()
        .success();

    // Assert
    assert!(tmp.path().join("ci/recorded.json").exists());
    BaselineScenario::command_in(root)
        .args(["check", "--max-exact", "0"])
        .assert()
        .success()
        .stdout(str::contains("Baseline: 1 groups suppressed"));
}

#[test]
fn baseline_then_check_passes_on_what_was_inherited_and_fails_on_what_is_added() {
    // Arrange
    let tmp = TempDir::new().expect("temp dir");
    Fixture::duplicated_crate_in(&tmp);
    let root = tmp.path().to_str().expect("utf-8 path");

    BaselineScenario::command_in(root)
        .args(["check", "--max-exact", "0"])
        .assert()
        .code(1);

    BaselineScenario::command_in(root)
        .args(["baseline"])
        .assert()
        .success();

    // Act & Assert
    BaselineScenario::command_in(root)
        .args([
            "--baseline",
            "dry4rust-baseline.json",
            "check",
            "--max-exact",
            "0",
        ])
        .assert()
        .success()
        .stdout(str::contains("Baseline: 1 groups suppressed"))
        .stdout(str::contains("Check passed"));

    let mut grown = fs::read_to_string(tmp.path().join("src/lib.rs")).expect("read");
    grown.push_str(
        "\npub fn summarise(numbers: Vec<i32>) -> i32 {\n    let mut acc = 0;\n    \
         for n in numbers.iter() {\n        if *n > 0 {\n            acc += *n;\n        \
         }\n    }\n    acc\n}\n",
    );
    fs::write(tmp.path().join("src/lib.rs"), grown).expect("write");

    BaselineScenario::command_in(root)
        .args([
            "--baseline",
            "dry4rust-baseline.json",
            "check",
            "--max-exact",
            "0",
        ])
        .assert()
        .code(1)
        .stdout(str::contains("Check FAILED"));
}

#[test]
fn check_over_a_baseline_that_does_not_parse_names_it_and_exits_two() {
    // Arrange
    let tmp = TempDir::new().expect("temp dir");
    Fixture::duplicated_crate_in(&tmp);
    fs::write(
        tmp.path().join("dry4rust-baseline.json"),
        "{ this is not json",
    )
    .expect("write");
    let file = Fixture::root_of(tmp.path()).join("dry4rust-baseline.json");
    let root = tmp.path().to_str().expect("utf-8 path");

    // Act & Assert
    BaselineScenario::command_in(root)
        .args(["--baseline", "dry4rust-baseline.json", "check"])
        .assert()
        .code(2)
        .stderr(str::contains(format!(
            "Error: baseline {file}: key must be a string"
        )));
}

#[test]
fn is_empty_reports_a_recording_of_a_clean_codebase() {
    // Arrange
    let (_, result) = Fixture::analysed("no_dupes");

    // Act
    let recorded = result.record_baseline();

    // Assert
    assert!(recorded.is_empty());
    assert_eq!(recorded.len(), 0);
}

#[test]
fn main_dispatches_the_baseline_subcommand_in_dry_run() {
    // Arrange & Act & Assert
    DryBinary::command()
        .arg("baseline")
        .arg("--dry-run")
        .arg("--path")
        .arg(Fixture::path("exact_dupes"))
        .assert()
        .success()
        .stdout(str::contains("would be recorded"));
}

#[test]
fn record_orders_entries_so_an_unchanged_codebase_writes_an_unchanged_file() {
    // Arrange
    let (_, result) = Fixture::analysed("mixed");

    // Act
    let first = result.record_baseline();
    let second = result.record_baseline();

    // Assert
    assert_eq!(
        first.entries(),
        second.entries(),
        "a baseline is committed, so a re-record of the same tree has to diff \
         as nothing at all"
    );
    let fingerprints: Vec<_> = first.entries().iter().map(|e| e.fingerprint()).collect();
    let mut sorted = fingerprints.clone();
    sorted.sort();
    assert_eq!(fingerprints, sorted);
}

#[test]
fn record_takes_every_group_the_result_holds() {
    // Arrange
    let (_, result) = Fixture::analysed("exact_dupes");

    // Act
    let recorded = result.record_baseline();

    // Assert
    assert_eq!(recorded.version(), FORMAT_VERSION);
    assert_eq!(recorded.len(), result.exact_groups().len());
    assert_eq!(recorded.entries()[0].kind(), BaselineKind::Exact);
}

#[test]
fn run_in_dry_run_names_what_it_would_record_without_writing_it() {
    // Arrange
    let tmp = TempDir::new().expect("temp dir");
    let (config, result) = Fixture::analysed("exact_dupes");

    // Act
    let text = BaselineCommand::new(
        Fixture::ports().baseline,
        &Fixture::root_of(tmp.path()),
        &config,
        &result,
        true,
    )
    .run()
    .expect("a dry run succeeds")
    .text()
    .to_string();

    // Assert
    assert!(text.contains("1 groups would be recorded"), "{text}");
    assert!(text.contains("process_data"), "{text}");
    assert!(!tmp.path().join("dry4rust-baseline.json").exists());
}

#[test]
fn run_outside_dry_run_writes_a_baseline_that_loads_back() {
    // Arrange
    let tmp = TempDir::new().expect("temp dir");
    let (config, result) = Fixture::analysed("exact_dupes");

    // Act
    let text = BaselineCommand::new(
        Fixture::ports().baseline,
        &Fixture::root_of(tmp.path()),
        &config,
        &result,
        false,
    )
    .run()
    .expect("recording succeeds")
    .text()
    .to_string();

    // Assert
    assert!(text.contains("Recorded 1 groups"), "{text}");
    let written = BaselineFileReader::new(Fixture::ports().baseline)
        .load(&Fixture::root_of(
            &tmp.path().join("dry4rust-baseline.json"),
        ))
        .expect("what was written is what this build reads");
    assert_eq!(written.len(), 1);
}

#[test]
fn run_over_a_clean_codebase_records_nothing_and_says_so() {
    // Arrange
    let tmp = TempDir::new().expect("temp dir");
    let (_, result) = Fixture::analysed("no_dupes");
    let config = Config::default().with_root(Fixture::root_of(tmp.path()));

    // Act
    let text = BaselineCommand::new(
        Fixture::ports().baseline,
        &Fixture::root_of(tmp.path()),
        &config,
        &result,
        false,
    )
    .run()
    .expect("recording succeeds")
    .text()
    .to_string();

    // Assert
    assert_eq!(
        text,
        format!(
            "Recorded 0 groups in {}.\n",
            tmp.path().join("dry4rust-baseline.json").display()
        )
    );
}

#[test]
fn run_twice_records_the_same_groups_rather_than_emptying_the_file() {
    // Arrange
    let tmp = TempDir::new().expect("temp dir");
    Fixture::duplicated_crate_in(&tmp);
    let root = tmp.path().to_str().expect("utf-8 path");
    BaselineScenario::command_in(root)
        .args(["baseline"])
        .assert()
        .success();
    let first = fs::read_to_string(tmp.path().join("dry4rust-baseline.json")).expect("read");

    // Act
    BaselineScenario::command_in(root)
        .args(["--baseline", "dry4rust-baseline.json", "baseline"])
        .assert()
        .success();

    // Assert
    let second = fs::read_to_string(tmp.path().join("dry4rust-baseline.json")).expect("read");
    assert_eq!(
        first, second,
        "recording judges nothing; a recording that judged against the previous \
         one would find nothing left to record and empty the file"
    );
}

#[test]
fn save_then_load_returns_what_was_recorded() {
    // Arrange
    let (_, result) = Fixture::analysed("exact_dupes");
    let recorded = result.record_baseline();
    let tmp = TempDir::new().expect("temp dir");
    let path = tmp.path().join("nested").join("dry4rust-baseline.json");

    // Act
    BaselineFileWriter::new(Fixture::ports().baseline)
        .save(&recorded, &Fixture::root_of(&path))
        .expect("the baseline is written");
    let read_back = BaselineFileReader::new(Fixture::ports().baseline)
        .load(&Fixture::root_of(&path))
        .expect("and read back");

    // Assert
    assert_eq!(read_back.version(), recorded.version());
    assert_eq!(read_back.entries(), recorded.entries());
}
