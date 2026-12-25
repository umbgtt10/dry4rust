// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use dry4rust::input::source_path::SourcePath;
use dry4rust::parsing::node::fingerprint::Fingerprint;
use dry4rust::parsing::node::node_kind::NodeKind;
use dry4rust::parsing::node::normalized_node::NormalizedNode;
use dry4rust::parsing::units::code_unit::CodeUnit;
use dry4rust::parsing::units::code_unit_kind::CodeUnitKind;
use dry4rust::parsing::units::sub_unit::SubUnit;

#[test]
fn into_code_unit_takes_its_parents_place_and_keeps_its_own_body() {
    // Arrange
    let body = NormalizedNode::with_children(
        NodeKind::Block,
        vec![NormalizedNode::leaf(NodeKind::Opaque); 2],
    );
    let unit = SubUnit::new(
        CodeUnitKind::LoopBody,
        body.clone(),
        3,
        String::from("loop body"),
    );
    let parent = CodeUnit {
        kind: CodeUnitKind::Function,
        name: String::from("outer"),
        file: SourcePath::new(String::from("src/outer.rs")),
        line_start: 4,
        line_end: 11,
        is_test: true,
        ..CodeUnit::default()
    };

    // Act
    let code_unit = unit.into_code_unit(&parent);

    // Assert
    assert_eq!(code_unit.kind, CodeUnitKind::LoopBody);
    assert_eq!(code_unit.name, "loop body");
    assert_eq!(
        code_unit.file,
        SourcePath::new(String::from("src/outer.rs"))
    );
    assert_eq!((code_unit.line_start, code_unit.line_end), (4, 11));
    assert_eq!(code_unit.signature, NormalizedNode::leaf(NodeKind::Opaque));
    assert_eq!(code_unit.fingerprint, Fingerprint::from_node(&body));
    assert_eq!(code_unit.body, body);
    assert_eq!(code_unit.node_count, 3);
    assert_eq!(code_unit.parent_name.as_deref(), Some("outer"));
    assert!(code_unit.is_test);
}

#[test]
fn new_keeps_the_node_count_it_was_given() {
    // Arrange & Act
    let unit = SubUnit::new(
        CodeUnitKind::Block,
        NormalizedNode::leaf(NodeKind::Opaque),
        7,
        String::from("block"),
    );

    // Assert
    assert_eq!(unit.node_count(), 7);
}
