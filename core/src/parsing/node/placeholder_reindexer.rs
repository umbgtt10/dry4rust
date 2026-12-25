// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;

use crate::parsing::node::node_kind::NodeKind;
use crate::parsing::node::normalized_node::NormalizedNode;
use crate::parsing::node::placeholder_kind::PlaceholderKind;
use crate::parsing::node::placeholder_order_collector::PlaceholderOrderCollector;

/// Renumbers the placeholders of a sub-tree from zero, per kind.
pub struct PlaceholderReindexer;

impl PlaceholderReindexer {
    /// Re-index all placeholders in a sub-tree so that indices start from 0
    /// per kind, assigned by first-occurrence depth-first order.
    /// This allows comparing sub-trees extracted from different function contexts.
    #[must_use]
    pub fn reindex_placeholders(node: &NormalizedNode) -> NormalizedNode {
        let mut collector = PlaceholderOrderCollector::new();
        collector.collect(node);
        let order = collector.into_order();

        // Build mapping: (kind, old_index) -> new sequential index per kind
        let mut counters: BTreeMap<PlaceholderKind, usize> = BTreeMap::new();
        let mut mapping: BTreeMap<(PlaceholderKind, usize), usize> = BTreeMap::new();
        for (kind, old_idx) in order {
            let counter = counters.entry(kind).or_insert(0);
            mapping.insert((kind, old_idx), *counter);
            *counter += 1;
        }

        Self::apply_reindex(node, &mapping)
    }

    /// Applies the reindex mapping to a node, returning a new node with remapped indices.
    fn apply_reindex(
        node: &NormalizedNode,
        mapping: &BTreeMap<(PlaceholderKind, usize), usize>,
    ) -> NormalizedNode {
        let kind = match node.kind() {
            NodeKind::Placeholder(kind, idx) => {
                let new_idx = mapping.get(&(*kind, *idx)).copied().unwrap_or(*idx);
                NodeKind::Placeholder(*kind, new_idx)
            }
            NodeKind::PatPlaceholder(kind, idx) => {
                let new_idx = mapping.get(&(*kind, *idx)).copied().unwrap_or(*idx);
                NodeKind::PatPlaceholder(*kind, new_idx)
            }
            NodeKind::TypePlaceholder(kind, idx) => {
                let new_idx = mapping.get(&(*kind, *idx)).copied().unwrap_or(*idx);
                NodeKind::TypePlaceholder(*kind, new_idx)
            }
            other => other.clone(),
        };
        let children = node
            .children()
            .iter()
            .map(|c| Self::apply_reindex(c, mapping))
            .collect();
        NormalizedNode::new(kind, children)
    }
}
