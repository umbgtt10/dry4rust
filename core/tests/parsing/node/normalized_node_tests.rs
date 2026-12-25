// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use dry4rust::parsing::node::bin_op_kind::BinOpKind;
use dry4rust::parsing::node::literal_kind::LiteralKind;
use dry4rust::parsing::node::node_kind::NodeKind;
use dry4rust::parsing::node::normalized_node::NormalizedNode;
use dry4rust::parsing::node::placeholder_kind::PlaceholderKind;
use dry4rust::parsing::rust::normalizer::normalization_context::NormalizationContext;

#[test]
fn context_assigns_sequential_indices() {
    // Arrange & Act
    let mut ctx = NormalizationContext::new();

    // Assert
    assert_eq!(ctx.placeholder("x", PlaceholderKind::Variable), 0);
    assert_eq!(ctx.placeholder("y", PlaceholderKind::Variable), 1);
    assert_eq!(ctx.placeholder("z", PlaceholderKind::Variable), 2);
}

#[test]
fn context_per_kind_counters_are_independent() {
    // Arrange & Act
    let mut ctx = NormalizationContext::new();
    let var_idx = ctx.placeholder("foo", PlaceholderKind::Variable);
    let fn_idx = ctx.placeholder("foo", PlaceholderKind::Function);
    let type_idx = ctx.placeholder("foo", PlaceholderKind::Type);
    // Each kind starts from 0 independently

    // Assert
    assert_eq!(var_idx, 0);
    assert_eq!(fn_idx, 0);
    assert_eq!(type_idx, 0);
}

#[test]
fn context_returns_same_index_for_same_name() {
    // Arrange & Act
    let mut ctx = NormalizationContext::new();
    let first = ctx.placeholder("x", PlaceholderKind::Variable);
    let second = ctx.placeholder("x", PlaceholderKind::Variable);

    // Assert
    assert_eq!(first, second);
    assert_eq!(first, 0);
}

#[test]
fn context_same_name_different_kind_are_distinct() {
    // Arrange & Act
    let mut ctx = NormalizationContext::new();
    ctx.placeholder("x", PlaceholderKind::Variable);
    ctx.placeholder("x", PlaceholderKind::Function);
    // Second variable should get index 1, not 0
    let y_var = ctx.placeholder("y", PlaceholderKind::Variable);

    // Assert
    assert_eq!(y_var, 1);
    let y_fn = ctx.placeholder("y", PlaceholderKind::Function);
    assert_eq!(y_fn, 1);
}

#[test]
fn count_nodes_basic() {
    // Arrange & Act
    let node = NormalizedNode::with_children(
        NodeKind::BinaryOp(BinOpKind::Add),
        vec![
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 0)),
            NormalizedNode::leaf(NodeKind::Literal(LiteralKind::Int)),
        ],
    );

    // Assert
    assert_eq!(NormalizedNode::count_nodes(&node), 3);
}

#[test]
fn count_nodes_skips_none_sentinels() {
    // Arrange & Act
    let node = NormalizedNode::with_children(
        NodeKind::If,
        vec![
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 0)),
            NormalizedNode::with_children(NodeKind::Block, vec![]),
            NormalizedNode::none(),
        ],
    );
    // If(1) + Placeholder(1) + Block(1) = 3 (None is not counted)

    // Assert
    assert_eq!(NormalizedNode::count_nodes(&node), 3);
}

#[test]
fn opt_with_a_value_returns_that_value() {
    // Arrange
    let inner = NormalizedNode::leaf(NodeKind::None);

    // Act
    let node = NormalizedNode::opt(Some(inner.clone()));

    // Assert
    assert_eq!(node, inner);
}

#[test]
fn opt_without_a_value_returns_the_none_sentinel() {
    // Arrange & Act
    let node = NormalizedNode::opt(None);

    // Assert
    assert!(node.is_none());
}
