// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use assert_cmd::Command;
use std::env::consts::EXE_SUFFIX;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command as StdCommand;
use std::sync::OnceLock;

use crate::target_directory::TargetDirectory;

const PROFILE: &str = if cfg!(debug_assertions) {
    "debug"
} else {
    "release"
};
const BUILD: &str = if cfg!(debug_assertions) {
    "cargo build -p cargo-dry4rust"
} else {
    "cargo build --release -p cargo-dry4rust"
};

pub struct DryBinary;

impl DryBinary {
    /// The built `cargo-dry4rust` binary, in the workspace's target directory
    /// under the profile these tests were built in.
    ///
    /// Found there rather than through `CARGO_BIN_EXE_*`, which cargo defines
    /// only for tests in the package that declares the binary -- and the binary
    /// is cli's, while these tests are not. `cargo_bin` would resolve it, and is
    /// deprecated. The target directory is asked of cargo once a test process.
    #[must_use]
    pub fn command() -> Command {
        Command::from_std(StdCommand::new(Self::workspace_binary()))
    }

    /// The same, with `--path` already pointing at `root`, which is how most
    /// scenarios start.
    #[must_use]
    pub fn command_in(root: &Path) -> Command {
        let mut command = Self::command();
        command.arg("--path").arg(root);
        command
    }

    /// `cargo-dry4rust` as cargo builds it into `target`. A binary that is not
    /// there fails the test, naming the build that puts it there.
    #[must_use]
    pub fn in_target(target: &Path) -> PathBuf {
        let binary = target
            .join(PROFILE)
            .join(format!("cargo-dry4rust{EXE_SUFFIX}"));
        assert!(
            binary.is_file(),
            "no cargo-dry4rust at {}: run `{BUILD}` first",
            binary.display()
        );
        binary
    }

    fn workspace_binary() -> &'static Path {
        static BINARY: OnceLock<PathBuf> = OnceLock::new();
        BINARY.get_or_init(|| Self::in_target(&TargetDirectory::of_workspace()))
    }
}
