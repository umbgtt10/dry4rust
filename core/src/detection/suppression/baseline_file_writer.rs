// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::ToString;

use crate::detection::suppression::baseline_file::BaselineFile;
use crate::detection::suppression::baseline_store::BaselineStore;
use crate::input::error::Error;
use crate::input::error::Result;
use crate::input::source_path::SourcePath;

/// Writes a baseline through the store it was built with.
pub struct BaselineFileWriter<'a> {
    store: &'a dyn BaselineStore,
}

impl<'a> BaselineFileWriter<'a> {
    #[must_use]
    pub const fn new(store: &'a dyn BaselineStore) -> Self {
        Self { store }
    }

    /// Write `file` to `path`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Baseline`] if the store cannot write it.
    pub fn save(&self, file: &BaselineFile, path: &SourcePath) -> Result<()> {
        self.store
            .save(path, file)
            .map_err(|failure| Error::Baseline {
                path: path.clone(),
                problem: failure.to_string(),
            })
    }
}
