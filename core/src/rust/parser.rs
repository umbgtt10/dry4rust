// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::ToString;
use alloc::vec::Vec;

use syn::visit::Visit;

use crate::error::Error;
use crate::rust::code_unit_extractor::CodeUnitExtractor;
use crate::source_path::SourcePath;
use syn::Attribute;
use syn::Ident;
use syn::parse_file as parse_syn_file;

pub use crate::code_unit::CodeUnit;
pub use crate::code_unit_kind::CodeUnitKind;

/// Check if attributes contain `#[test]`.
#[must_use]
pub fn has_test_attr(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| attr.path().is_ident("test"))
}

/// Check if attributes contain `#[cfg(test)]`.
#[must_use]
pub fn has_cfg_test_attr(attrs: &[Attribute]) -> bool {
    attrs.iter().any(|attr| {
        attr.path().is_ident("cfg")
            && attr
                .parse_args::<Ident>()
                .is_ok_and(|ident| ident == "test")
    })
}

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
