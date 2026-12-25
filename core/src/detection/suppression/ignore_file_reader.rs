// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::detection::suppression::ignore_file::IgnoreFile;
use crate::detection::suppression::ignore_store::IgnoreStore;
use crate::input::error::Error;
use crate::input::source_path::SourcePath;
use crate::input::storage_failure::StorageFailure;

/// Reads a project's ignore file through the store it was built with.
pub struct IgnoreFileReader<'a> {
    store: &'a dyn IgnoreStore,
}

impl<'a> IgnoreFileReader<'a> {
    #[must_use]
    pub const fn new(store: &'a dyn IgnoreStore) -> Self {
        Self { store }
    }

    /// Read the ignore file under `root`, or an empty one if there is none
    /// there.
    ///
    /// Unlike a baseline, an absent ignore file is the ordinary case: most
    /// projects suppress nothing, and that is indistinguishable from a project
    /// that has not started yet. One that is there and cannot be read or
    /// parsed is not passed over: read as empty, every suppression it holds
    /// would come back as a finding, and `ignore` would write over it.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Ignore`] naming the file and what the store said when
    /// it is there and cannot be read.
    pub fn load(&self, root: &SourcePath) -> Result<IgnoreFile, Error> {
        let path = IgnoreFile::path_in(root);
        match self.store.load(&path) {
            Ok(file) => Ok(file),
            Err(StorageFailure::Missing(_)) => Ok(IgnoreFile::default()),
            Err(StorageFailure::Failed(problem)) => Err(Error::Ignore { path, problem }),
        }
    }
}
