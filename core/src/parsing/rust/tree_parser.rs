// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;
use alloc::string::ToString;
use alloc::vec::Vec;

use crate::input::error::Error;
use crate::input::source_path::SourcePath;
use crate::input::source_tree::SourceTree;
use crate::parsing::rust::parser::parse_source;
use crate::parsing::units::code_unit::CodeUnit;

/// Reads Rust files from the tree it was built with and extracts their code
/// units.
///
/// A lower-level convenience: prefer [`crate::parsing::rust::rust_analyzer::RustAnalyzer`]
/// with [`crate::detection::analysis::Analysis::analyze`] for the full pipeline.
pub struct TreeParser<'a> {
    tree: &'a dyn SourceTree,
}

impl<'a> TreeParser<'a> {
    #[must_use]
    pub const fn new(tree: &'a dyn SourceTree) -> Self {
        Self { tree }
    }

    /// Read a single Rust file and extract its code units.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Read`] when the tree cannot read the file, and
    /// [`Error::Parse`] when it is not Rust `syn` can parse.
    pub fn parse_file(
        &self,
        path: &SourcePath,
        min_node_count: usize,
        min_line_count: usize,
    ) -> Result<Vec<CodeUnit>, Error> {
        let content = self.tree.read_source(path).map_err(|e| Error::Read {
            path: path.clone(),
            reason: e.to_string(),
        })?;

        parse_source(path, &content, min_node_count, min_line_count)
    }

    /// Parse every file in `paths` and collect their code units, with a
    /// warning for each file that could not be read or parsed.
    #[must_use]
    pub fn parse_files(
        &self,
        paths: &[SourcePath],
        min_node_count: usize,
        min_line_count: usize,
    ) -> (Vec<CodeUnit>, Vec<String>) {
        let mut units = Vec::new();
        let mut warnings = Vec::new();

        for path in paths {
            match self.parse_file(path, min_node_count, min_line_count) {
                Ok(file_units) => units.extend(file_units),
                Err(warning) => warnings.push(warning.to_string()),
            }
        }

        (units, warnings)
    }
}
