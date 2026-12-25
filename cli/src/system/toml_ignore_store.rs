// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use dry4rust::detection::suppression::ignore_file::IgnoreFile;
use dry4rust::detection::suppression::ignore_store::IgnoreStore;
use dry4rust::input::source_path::SourcePath;
use dry4rust::input::storage_failure::StorageFailure;
use toml::de::Error;
use toml::from_str;
use toml::to_string_pretty;

use crate::system::disk_file::DiskFile;
use crate::system::ignore_document::IgnoreDocument;

// The ignore file on disk, in TOML.
#[derive(Debug, Clone, Copy, Default)]
pub struct TomlIgnoreStore;

impl TomlIgnoreStore {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    fn document(content: &str) -> Result<IgnoreDocument, Error> {
        from_str(content)
    }
}

impl IgnoreStore for TomlIgnoreStore {
    fn load(&self, file: &SourcePath) -> Result<IgnoreFile, StorageFailure> {
        DiskFile::new(file)
            .parsed(Self::document)
            .map(IgnoreFile::from)
    }

    fn remove(&self, file: &SourcePath) -> Result<(), StorageFailure> {
        DiskFile::new(file).remove()
    }

    fn save(&self, file: &SourcePath, ignore: &IgnoreFile) -> Result<(), StorageFailure> {
        let content = to_string_pretty(&IgnoreDocument::from(ignore)).map_err(|error| {
            StorageFailure::Failed(format!("Failed to serialize ignore file: {error}"))
        })?;
        DiskFile::new(file).write(&content)
    }
}
