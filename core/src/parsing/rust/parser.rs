// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::ToString;
use alloc::vec::Vec;

use syn::visit::Visit;

use crate::input::error::Error;
use crate::input::source_path::SourcePath;
use crate::parsing::rust::code_unit_extractor::CodeUnitExtractor;
use syn::parse_file as parse_syn_file;

pub use crate::parsing::units::code_unit::CodeUnit;
pub use crate::parsing::units::code_unit_kind::CodeUnitKind;

/// Parse Rust source code and extract code units.
///
/// This is the core parsing entry point used by `RustAnalyzer`.
/// `path` is used for diagnostics and naming only.
/// Test code is always included but tagged with `is_test: true`;
/// filtering is handled by the caller.
pub fn parse_source(
    path: &SourcePath,
    source: &str,
    min_node_count: usize,
    min_line_count: usize,
) -> Result<Vec<CodeUnit>, Error> {
    let file = parse_syn_file(source).map_err(|e| Error::Parse {
        path: path.clone(),
        reason: e.to_string(),
    })?;

    let mut extractor = CodeUnitExtractor::new(path.clone(), min_node_count, min_line_count);
    extractor.visit_file(&file);

    Ok(extractor.into_units())
}
