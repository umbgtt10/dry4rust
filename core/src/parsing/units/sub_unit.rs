// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::string::String;

use crate::parsing::node::fingerprint::Fingerprint;
use crate::parsing::node::node_kind::NodeKind;
use crate::parsing::node::normalized_node::NormalizedNode;
use crate::parsing::units::code_unit::CodeUnit;
use crate::parsing::units::code_unit_kind::CodeUnitKind;

/// A sub-unit extracted from a normalized function body.
pub struct SubUnit {
    kind: CodeUnitKind,
    node: NormalizedNode,
    node_count: usize,
    description: String,
}

impl SubUnit {
    #[must_use]
    pub const fn new(
        kind: CodeUnitKind,
        node: NormalizedNode,
        node_count: usize,
        description: String,
    ) -> Self {
        Self {
            kind,
            node,
            node_count,
            description,
        }
    }

    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    /// The code unit this sub-unit is inside `parent`: its own kind, body and
    /// size, named by its description, at the parent's file and lines and
    /// carrying the parent's name and test flag.
    #[must_use]
    pub fn into_code_unit(self, parent: &CodeUnit) -> CodeUnit {
        let fingerprint = Fingerprint::from_node(&self.node);
        CodeUnit {
            kind: self.kind,
            name: self.description,
            file: parent.file.clone(),
            line_start: parent.line_start,
            line_end: parent.line_end,
            signature: NormalizedNode::leaf(NodeKind::Opaque),
            body: self.node,
            fingerprint,
            node_count: self.node_count,
            parent_name: Some(parent.name.clone()),
            is_test: parent.is_test,
        }
    }

    #[must_use]
    pub const fn kind(&self) -> &CodeUnitKind {
        &self.kind
    }

    #[must_use]
    pub const fn node(&self) -> &NormalizedNode {
        &self.node
    }

    #[must_use]
    pub const fn node_count(&self) -> usize {
        self.node_count
    }
}
