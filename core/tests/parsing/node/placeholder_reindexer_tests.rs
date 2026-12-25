// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use dry4rust::parsing::node::bin_op_kind::BinOpKind;
use dry4rust::parsing::node::literal_kind::LiteralKind;
use dry4rust::parsing::node::node_kind::NodeKind;
use dry4rust::parsing::node::normalized_node::NormalizedNode;
use dry4rust::parsing::node::placeholder_kind::PlaceholderKind;
use dry4rust::parsing::node::placeholder_reindexer::PlaceholderReindexer;

#[test]
fn reindex_handles_multiple_placeholder_kinds() {
    // Arrange & Act
    let node = NormalizedNode::with_children(
        NodeKind::Call,
        vec![
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Function, 3)),
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 5)),
            NormalizedNode::with_children(
                NodeKind::Cast,
                vec![
                    NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 5)),
                    NormalizedNode::leaf(NodeKind::TypePlaceholder(PlaceholderKind::Type, 2)),
                ],
            ),
        ],
    );
    let reindexed = PlaceholderReindexer::reindex_placeholders(&node);
    let expected = NormalizedNode::with_children(
        NodeKind::Call,
        vec![
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Function, 0)),
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 0)),
            NormalizedNode::with_children(
                NodeKind::Cast,
                vec![
                    NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 0)),
                    NormalizedNode::leaf(NodeKind::TypePlaceholder(PlaceholderKind::Type, 0)),
                ],
            ),
        ],
    );

    // Assert
    assert_eq!(reindexed, expected);
}

#[test]
fn reindex_makes_equivalent_subtrees_equal() {
    // Arrange & Act
    let subtree1 = NormalizedNode::with_children(
        NodeKind::Block,
        vec![
            NormalizedNode::with_children(
                NodeKind::LetBinding,
                vec![
                    NormalizedNode::leaf(NodeKind::PatPlaceholder(PlaceholderKind::Variable, 2)),
                    NormalizedNode::none(),
                    NormalizedNode::with_children(
                        NodeKind::BinaryOp(BinOpKind::Add),
                        vec![
                            NormalizedNode::leaf(NodeKind::Placeholder(
                                PlaceholderKind::Variable,
                                0,
                            )),
                            NormalizedNode::leaf(NodeKind::Literal(LiteralKind::Int)),
                        ],
                    ),
                    NormalizedNode::none(),
                ],
            ),
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 2)),
        ],
    );
    let subtree2 = NormalizedNode::with_children(
        NodeKind::Block,
        vec![
            NormalizedNode::with_children(
                NodeKind::LetBinding,
                vec![
                    NormalizedNode::leaf(NodeKind::PatPlaceholder(PlaceholderKind::Variable, 7)),
                    NormalizedNode::none(),
                    NormalizedNode::with_children(
                        NodeKind::BinaryOp(BinOpKind::Add),
                        vec![
                            NormalizedNode::leaf(NodeKind::Placeholder(
                                PlaceholderKind::Variable,
                                5,
                            )),
                            NormalizedNode::leaf(NodeKind::Literal(LiteralKind::Int)),
                        ],
                    ),
                    NormalizedNode::none(),
                ],
            ),
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 7)),
        ],
    );

    // Assert
    assert_ne!(subtree1, subtree2);
    assert_eq!(
        PlaceholderReindexer::reindex_placeholders(&subtree1),
        PlaceholderReindexer::reindex_placeholders(&subtree2)
    );
}

#[test]
fn reindex_preserves_same_placeholder_identity() {
    // Arrange & Act
    let node = NormalizedNode::with_children(
        NodeKind::BinaryOp(BinOpKind::Add),
        vec![
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 3)),
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 3)),
        ],
    );
    let reindexed = PlaceholderReindexer::reindex_placeholders(&node);
    let expected = NormalizedNode::with_children(
        NodeKind::BinaryOp(BinOpKind::Add),
        vec![
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 0)),
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 0)),
        ],
    );

    // Assert
    assert_eq!(reindexed, expected);
}

#[test]
fn reindex_remaps_from_zero() {
    // Arrange & Act
    let node = NormalizedNode::with_children(
        NodeKind::BinaryOp(BinOpKind::Add),
        vec![
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 5)),
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 8)),
        ],
    );
    let reindexed = PlaceholderReindexer::reindex_placeholders(&node);
    let expected = NormalizedNode::with_children(
        NodeKind::BinaryOp(BinOpKind::Add),
        vec![
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 0)),
            NormalizedNode::leaf(NodeKind::Placeholder(PlaceholderKind::Variable, 1)),
        ],
    );

    // Assert
    assert_eq!(reindexed, expected);
}
