// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use dry4rust::input::config_source::ConfigSource;
use dry4rust::input::file_config::FileConfig;
use dry4rust::input::source_path::SourcePath;
use dry4rust::input::storage_failure::StorageFailure;
use std::collections::BTreeMap;

// Configuration held in memory: what each `dry4rust.toml` and each
// `Cargo.toml`'s metadata table would state, by the file's path.
#[derive(Debug, Clone, Default)]
pub struct InMemoryConfigSource {
    files: BTreeMap<SourcePath, FileConfig>,
    manifests: BTreeMap<SourcePath, FileConfig>,
    unreadable: BTreeMap<SourcePath, String>,
}

impl InMemoryConfigSource {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_file_config(self, path: &str, config: FileConfig) -> Self {
        let mut files = self.files;
        files.insert(SourcePath::new(String::from(path)), config);
        Self { files, ..self }
    }

    #[must_use]
    pub fn with_package_metadata(self, path: &str, config: FileConfig) -> Self {
        let mut manifests = self.manifests;
        manifests.insert(SourcePath::new(String::from(path)), config);
        Self { manifests, ..self }
    }

    #[must_use]
    pub fn with_unreadable(self, path: &str, reason: &str) -> Self {
        let mut unreadable = self.unreadable;
        unreadable.insert(SourcePath::new(String::from(path)), String::from(reason));
        Self { unreadable, ..self }
    }

    fn held(
        &self,
        stated: &BTreeMap<SourcePath, FileConfig>,
        path: &SourcePath,
    ) -> Result<FileConfig, StorageFailure> {
        if let Some(reason) = self.unreadable.get(path) {
            return Err(StorageFailure::Failed(reason.clone()));
        }
        stated
            .get(path)
            .cloned()
            .ok_or_else(|| StorageFailure::Missing(String::from("no such file")))
    }
}

impl ConfigSource for InMemoryConfigSource {
    fn file_config(&self, file: &SourcePath) -> Result<FileConfig, StorageFailure> {
        self.held(&self.files, file)
    }

    fn package_metadata(&self, manifest: &SourcePath) -> Result<FileConfig, StorageFailure> {
        self.held(&self.manifests, manifest)
    }
}
