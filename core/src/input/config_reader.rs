// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use core::result::Result as StdResult;

use crate::input::config::Config;
use crate::input::config_source::ConfigSource;
use crate::input::error::Error;
use crate::input::error::Result;
use crate::input::file_config::FileConfig;
use crate::input::source_path::SourcePath;
use crate::input::storage_failure::StorageFailure;

const CONFIG_FILE: &str = "dry4rust.toml";
const MANIFEST_FILE: &str = "Cargo.toml";

/// Reads a run's configuration through the source it was built with.
pub struct ConfigReader<'a> {
    source: &'a dyn ConfigSource,
}

impl<'a> ConfigReader<'a> {
    #[must_use]
    pub const fn new(source: &'a dyn ConfigSource) -> Self {
        Self { source }
    }

    /// Load config with the following precedence:
    /// 1. CLI overrides (applied by the caller after this method)
    /// 2. dry4rust.toml in the project root
    /// 3. `[package.metadata.dry4rust]` in Cargo.toml
    /// 4. Defaults
    ///
    /// A file that is not there states nothing, because a project with no
    /// configuration is the ordinary case. A file that is there and cannot be
    /// read or parsed is not passed over, and neither is one that parses and
    /// then states an impossible value: either way the caller asked for
    /// something the tool would not do, and saying so is the only way they
    /// find out.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Config`] naming the file and what refused it when
    /// one is there and cannot be read as configuration, and
    /// [`Error::InvalidConfig`] naming the first field whose value falls
    /// outside the range it allows.
    pub fn load(&self, root: &SourcePath) -> Result<Config> {
        let config = Config::default().with_root(root.clone());
        let manifest = root.join(MANIFEST_FILE);
        let config =
            Self::stated(&manifest, self.source.package_metadata(&manifest))?.apply_to(config)?;
        let file = root.join(CONFIG_FILE);
        Self::stated(&file, self.source.file_config(&file))?.apply_to(config)
    }

    fn stated(
        file: &SourcePath,
        read: StdResult<FileConfig, StorageFailure>,
    ) -> Result<FileConfig> {
        match read {
            Ok(stated) => Ok(stated),
            Err(StorageFailure::Missing(_)) => Ok(FileConfig::default()),
            Err(StorageFailure::Failed(problem)) => Err(Error::Config {
                path: file.clone(),
                problem,
            }),
        }
    }
}
