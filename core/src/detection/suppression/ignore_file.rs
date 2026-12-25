// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use crate::detection::groups::duplicate_group::DuplicateGroup;
use crate::detection::suppression::ignore_entry::IgnoreEntry;
use crate::input::source_path::SourcePath;
use crate::parsing::node::fingerprint::Fingerprint;

const IGNORE_FILE_NAME: &str = ".dry4rust-ignore.toml";

/// The suppressions a project has decided to keep.
///
/// Every operation that changes the file takes it by value and hands back the
/// changed one, so a caller cannot half-apply a change and cannot be handed a
/// file that something else is still writing to.
#[derive(Debug, Clone, Default)]
pub struct IgnoreFile {
    ignore: Vec<IgnoreEntry>,
}

impl IgnoreFile {
    #[must_use]
    pub const fn new(ignore: Vec<IgnoreEntry>) -> Self {
        Self { ignore }
    }

    /// Whether this fingerprint is suppressed.
    #[must_use]
    pub fn contains(&self, fingerprint: &Fingerprint) -> bool {
        let hex = fingerprint.to_hex();
        self.ignore.iter().any(|entry| entry.fingerprint == hex)
    }

    #[must_use]
    pub fn ignore(&self) -> &[IgnoreEntry] {
        &self.ignore
    }

    /// Where the ignore file lives for a project root.
    #[must_use]
    pub fn path_in(root: &SourcePath) -> SourcePath {
        root.join(IGNORE_FILE_NAME)
    }

    /// The groups this file does not suppress.
    #[must_use]
    pub fn retain_unsuppressed(&self, groups: Vec<DuplicateGroup>) -> Vec<DuplicateGroup> {
        groups
            .into_iter()
            .filter(|group| !self.contains(&group.fingerprint()))
            .collect()
    }

    /// The entries whose fingerprint no longer matches anything live.
    ///
    /// An entry whose fingerprint is not valid hex is always stale: nothing
    /// this tool produces could match it.
    #[must_use]
    pub fn stale(&self, live: &BTreeSet<Fingerprint>) -> Vec<&IgnoreEntry> {
        self.ignore
            .iter()
            .filter(|entry| !Self::is_live(entry, live))
            .collect()
    }

    /// The same file with `fingerprint` suppressed, or unchanged if it already
    /// was.
    #[must_use]
    pub fn with_ignored(
        self,
        fingerprint: &Fingerprint,
        reason: Option<String>,
        members: Vec<String>,
    ) -> Self {
        let hex = fingerprint.to_hex();
        if self.ignore.iter().any(|entry| entry.fingerprint == hex) {
            return self;
        }
        let mut file = self;
        file.ignore.push(IgnoreEntry {
            fingerprint: hex,
            reason,
            members,
        });
        file
    }

    /// The same file without `fingerprint`, and whether it was there to remove.
    #[must_use]
    pub fn without(self, fingerprint: &str) -> (Self, bool) {
        let mut file = self;
        let before = file.ignore.len();
        file.ignore.retain(|entry| entry.fingerprint != fingerprint);
        let removed = file.ignore.len() < before;
        (file, removed)
    }

    /// The same file with the stale entries taken out, and those entries.
    #[must_use]
    pub fn without_stale(self, live: &BTreeSet<Fingerprint>) -> (Self, Vec<IgnoreEntry>) {
        let (kept, stale) = self
            .ignore
            .into_iter()
            .partition(|entry| Self::is_live(entry, live));
        (Self { ignore: kept }, stale)
    }

    fn is_live(entry: &IgnoreEntry, live: &BTreeSet<Fingerprint>) -> bool {
        Fingerprint::from_hex(&entry.fingerprint).is_some_and(|fp| live.contains(&fp))
    }
}
