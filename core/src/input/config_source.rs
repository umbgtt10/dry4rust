// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use crate::input::file_config::FileConfig;
use crate::input::source_path::SourcePath;
use crate::input::storage_failure::StorageFailure;

// Configuration as the two files that can state it spell it: a `dry4rust.toml`,
// and the `[package.metadata.dry4rust]` table of a `Cargo.toml`. `Missing` when
// the file is not there, and a manifest without the table states nothing; a
// file that is there and cannot be read, parsed or taken as configuration is
// `Failed`, in the words of whatever refused it.
pub trait ConfigSource {
    fn file_config(&self, file: &SourcePath) -> Result<FileConfig, StorageFailure>;

    fn package_metadata(&self, manifest: &SourcePath) -> Result<FileConfig, StorageFailure>;
}
