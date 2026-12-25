// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::vec;

use crate::cli::cli_error::CliError;
use crate::cli::cli_error::CliResult;
use crate::cli::command_outcome::CommandOutcome;
use crate::detection::suppression::ignore_file_reader::IgnoreFileReader;
use crate::detection::suppression::ignore_file_writer::IgnoreFileWriter;
use crate::detection::suppression::ignore_store::IgnoreStore;
use crate::input::source_path::SourcePath;
use crate::parsing::node::fingerprint::Fingerprint;

/// `ignore`: record one fingerprint as a duplicate that is meant to be there.
pub struct IgnoreCommand<'a> {
    store: &'a dyn IgnoreStore,
    root: &'a SourcePath,
    fingerprint: &'a str,
    reason: Option<&'a str>,
}

impl<'a> IgnoreCommand<'a> {
    #[must_use]
    pub const fn new(
        store: &'a dyn IgnoreStore,
        root: &'a SourcePath,
        fingerprint: &'a str,
        reason: Option<&'a str>,
    ) -> Self {
        Self {
            store,
            root,
            fingerprint,
            reason,
        }
    }

    /// Add the fingerprint to the ignore file.
    ///
    /// # Errors
    ///
    /// Returns [`CliError::InvalidFingerprint`] if the string is not a
    /// fingerprint this tool could have produced, [`CliError::Analysis`] if the
    /// ignore file is there and cannot be read, and [`CliError::Io`] if it
    /// cannot be written.
    pub fn run(&self) -> CliResult<CommandOutcome> {
        let fingerprint = Fingerprint::from_hex(self.fingerprint)
            .ok_or_else(|| CliError::InvalidFingerprint(self.fingerprint.to_owned()))?;
        let ignore_file = IgnoreFileReader::new(self.store)
            .load(self.root)?
            .with_ignored(&fingerprint, self.reason.map(ToOwned::to_owned), vec![]);
        IgnoreFileWriter::new(self.store).save(&ignore_file, self.root)?;
        Ok(CommandOutcome::succeeded(format!(
            "Added {} to ignore list.\n",
            self.fingerprint
        )))
    }
}
