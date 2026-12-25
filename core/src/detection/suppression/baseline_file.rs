// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::vec::Vec;

use crate::detection::groups::duplicate_group::DuplicateGroup;
use crate::detection::suppression::baseline_constants::DEFAULT_BASELINE_FILE;
use crate::detection::suppression::baseline_entry::BaselineEntry;
use crate::detection::suppression::baseline_kind::BaselineKind;
use crate::input::source_path::SourcePath;

/// The duplication a codebase already had when the baseline was recorded.
#[derive(Debug, Clone)]
pub struct BaselineFile {
    /// The format the entries are written in.
    version: u32,
    /// Every group that was there at the time.
    entries: Vec<BaselineEntry>,
}

impl BaselineFile {
    #[must_use]
    pub const fn new(version: u32, entries: Vec<BaselineEntry>) -> Self {
        Self { version, entries }
    }

    /// Whether some entry accounts for `group` in full.
    #[must_use]
    pub fn admits(&self, kind: BaselineKind, group: &DuplicateGroup) -> bool {
        self.entries.iter().any(|entry| entry.admits(kind, group))
    }

    /// Where the baseline lives for a given root.
    ///
    /// A relative path is taken as relative to the analysed root, so a
    /// `dry4rust.toml` naming one means the same thing wherever it is run from.
    #[must_use]
    pub fn baseline_path(root: &SourcePath, configured: Option<&SourcePath>) -> SourcePath {
        match configured {
            Some(named) if named.is_absolute() => named.clone(),
            Some(named) => root.join(named.as_given()),
            None => root.join(DEFAULT_BASELINE_FILE),
        }
    }

    #[must_use]
    pub fn entries(&self) -> &[BaselineEntry] {
        &self.entries
    }

    /// Whether it records nothing at all.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// How many groups this baseline records.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub const fn version(&self) -> u32 {
        self.version
    }
}
