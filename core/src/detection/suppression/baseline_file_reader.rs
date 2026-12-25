// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::format;
use alloc::string::String;

use crate::detection::suppression::baseline_constants::FORMAT_VERSION;
use crate::detection::suppression::baseline_file::BaselineFile;
use crate::detection::suppression::baseline_store::BaselineStore;
use crate::input::error::Error;
use crate::input::error::Result;
use crate::input::source_path::SourcePath;
use crate::input::storage_failure::StorageFailure;

/// Reads a baseline through the store it was built with.
pub struct BaselineFileReader<'a> {
    store: &'a dyn BaselineStore,
}

impl<'a> BaselineFileReader<'a> {
    #[must_use]
    pub const fn new(store: &'a dyn BaselineStore) -> Self {
        Self { store }
    }

    /// Read the baseline at `path`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Baseline`] when the file is missing, unreadable,
    /// malformed, or written in a format this build does not read. A baseline
    /// that cannot be applied is never treated as an empty one: that would
    /// quietly turn every inherited finding into a new one.
    pub fn load(&self, path: &SourcePath) -> Result<BaselineFile> {
        let file = self.store.load(path).map_err(|failure| Error::Baseline {
            path: path.clone(),
            problem: match failure {
                StorageFailure::Missing(_) => {
                    String::from("no such file; record one with `cargo dry4rust baseline`")
                }
                StorageFailure::Failed(reason) => reason,
            },
        })?;
        if file.version() == FORMAT_VERSION {
            Ok(file)
        } else {
            Err(Error::Baseline {
                path: path.clone(),
                problem: format!(
                    "written in format {}, this build reads format {FORMAT_VERSION}; \
                     re-record it with `cargo dry4rust baseline`",
                    file.version()
                ),
            })
        }
    }
}
