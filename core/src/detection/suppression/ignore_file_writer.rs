// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::detection::suppression::ignore_file::IgnoreFile;
use crate::detection::suppression::ignore_store::IgnoreStore;
use crate::input::source_path::SourcePath;
use crate::input::storage_failure::StorageFailure;

/// Writes a project's ignore file through the store it was built with, and
/// takes the file away when there is nothing left to record.
pub struct IgnoreFileWriter<'a> {
    store: &'a dyn IgnoreStore,
}

impl<'a> IgnoreFileWriter<'a> {
    #[must_use]
    pub const fn new(store: &'a dyn IgnoreStore) -> Self {
        Self { store }
    }

    /// Take the ignore file under `root` away, and say nothing if it was not
    /// there.
    ///
    /// # Errors
    ///
    /// Returns what the store said if the file exists and cannot be removed.
    pub fn remove_from(&self, root: &SourcePath) -> Result<(), StorageFailure> {
        match self.store.remove(&IgnoreFile::path_in(root)) {
            Err(StorageFailure::Missing(_)) => Ok(()),
            outcome => outcome,
        }
    }

    /// Write `file` to the project root, or take the file away when it records
    /// nothing.
    ///
    /// An empty suppression list makes exactly the claim that no suppression
    /// list makes, and `IgnoreFileReader::load` cannot tell them apart. `cleanup`
    /// pruning the last entry is the one path that produces one, and a file
    /// reading `ignore = []` is residue rather than a record.
    ///
    /// # Errors
    ///
    /// Returns what the store said if the file cannot be serialized, written
    /// or removed.
    pub fn save(&self, file: &IgnoreFile, root: &SourcePath) -> Result<(), StorageFailure> {
        if file.ignore().is_empty() {
            return self.remove_from(root);
        }
        self.store.save(&IgnoreFile::path_in(root), file)
    }
}
