// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

//! Tests for the analysis pipeline, which needs syn to build its test data.
//! These tests exercise fingerprint, similarity, duplicate-group, and sub-unit functionality
//! Every case is driven from syn-parsed Rust source.

use crate::common::baseline_recording;
use crate::common::group;
use crate::common::result_with;
use crate::support::in_memory_source_tree::InMemorySourceTree;
use dry4rust::detection::analysis::Analysis;
use dry4rust::detection::groups::duplicate_group::DuplicateGroup;
use dry4rust::detection::groups::duplication_stats::DuplicationStats;
use dry4rust::detection::near_duplicate::near_duplicate_finder::NearDuplicateFinder;
use dry4rust::detection::near_duplicate::similarity::similarity_score;
use dry4rust::detection::suppression::baseline_filter::BaselineFilter;
use dry4rust::detection::suppression::baseline_kind::BaselineKind;
use dry4rust::detection::suppression::ignore_file::IgnoreFile;
use dry4rust::input::config::Config;
use dry4rust::input::source_path::SourcePath;
use dry4rust::parsing::node::fingerprint::Fingerprint;
use dry4rust::parsing::node::node_kind::NodeKind;
use dry4rust::parsing::node::normalized_node::NormalizedNode;
use dry4rust::parsing::node::placeholder_reindexer::PlaceholderReindexer;
use dry4rust::parsing::rust::normalizer::normalization_context::NormalizationContext;
use dry4rust::parsing::rust::parser::{self, CodeUnit, CodeUnitKind};
use dry4rust::parsing::rust::rust_analyzer::RustAnalyzer;
use dry4rust::parsing::units::sub_unit_extractor::SubUnitExtractor;
use parser::parse_source;
use std::collections::BTreeSet;
use syn::Expr;
use syn::ItemFn;
use syn::parse_str;

const DUPLICATED: &str = r"pub fn process_data(input: Vec<i32>) -> i32 {
    let mut sum = 0;
    for item in input.iter() {
        if *item > 0 {
            sum += *item;
        }
    }
    sum
}

pub fn compute_total(values: Vec<i32>) -> i32 {
    let mut sum = 0;
    for value in values.iter() {
        if *value > 0 {
            sum += *value;
        }
    }
    sum
}
";
const DUPLICATED_IN_TESTS: &str = r"#[cfg(test)]
mod tests {
    pub fn process_data(input: Vec<i32>) -> i32 {
        let mut sum = 0;
        for item in input.iter() {
            if *item > 0 {
                sum += *item;
            }
        }
        sum
    }

    pub fn compute_total(values: Vec<i32>) -> i32 {
        let mut sum = 0;
        for value in values.iter() {
            if *value > 0 {
                sum += *value;
            }
        }
        sum
    }
}
";
const DUPLICATED_TWICE: &str = r"pub fn process_data(input: Vec<i32>) -> i32 {
    let mut sum = 0;
    for item in input.iter() {
        if *item > 0 {
            sum += *item;
        }
    }
    sum
}

pub fn compute_total(values: Vec<i32>) -> i32 {
    let mut sum = 0;
    for value in values.iter() {
        if *value > 0 {
            sum += *value;
        }
    }
    sum
}

pub fn join_names(names: Vec<String>) -> String {
    let mut joined = String::new();
    for name in names.iter() {
        joined.push_str(name);
        joined.push(',');
    }
    joined
}

pub fn join_labels(labels: Vec<String>) -> String {
    let mut joined = String::new();
    for label in labels.iter() {
        joined.push_str(label);
        joined.push(',');
    }
    joined
}
";

// The analysis of one file at /project/lib.rs holding `source`.
fn analysis_of(source: &str, config: &Config, baseline: &BaselineFilter) -> Analysis {
    Analysis::analyze(
        &RustAnalyzer::new(),
        &InMemorySourceTree::new().with_file("/project/lib.rs", source),
        &[SourcePath::new(String::from("/project/lib.rs"))],
        &config
            .clone()
            .with_root(SourcePath::new(String::from("/project"))),
        &IgnoreFile::default(),
        baseline,
    )
}

fn expr_similarity(code1: &str, code2: &str) -> f64 {
    let e1 = parse_expr(code1);
    let e2 = parse_expr(code2);
    let mut ctx1 = NormalizationContext::new();
    let mut ctx2 = NormalizationContext::new();
    let n1 = ctx1.normalize_expr(&e1);
    let n2 = ctx2.normalize_expr(&e2);
    similarity_score(&n1, &n2)
}

fn fn_body_similarity(code1: &str, code2: &str) -> f64 {
    let f1 = parse_fn(code1);
    let f2 = parse_fn(code2);
    let b1 = NormalizationContext::normalize_item_fn(&f1).body;
    let b2 = NormalizationContext::normalize_item_fn(&f2).body;
    similarity_score(&b1, &b2)
}

fn make_units(code: &str) -> Vec<CodeUnit> {
    parse_source(&SourcePath::new(String::from("test.rs")), code, 1, 0).unwrap()
}

fn parse_and_extract_body(code: &str) -> NormalizedNode {
    let f = parse_fn(code);

    NormalizationContext::normalize_item_fn(&f).body
}

fn parse_expr(code: &str) -> Expr {
    parse_str::<Expr>(code).unwrap()
}

fn parse_fn(code: &str) -> ItemFn {
    parse_str::<ItemFn>(code).unwrap()
}

#[test]
fn analyze_by_default_reports_the_duplication_in_test_code() {
    // Arrange
    let config = Config::default();

    // Act
    let result = analysis_of(DUPLICATED_IN_TESTS, &config, &BaselineFilter::none());

    // Assert
    assert_eq!(result.exact_groups().len(), 1);
}

#[test]
fn analyze_over_a_written_crate_reports_the_duplication_in_it() {
    // Arrange -- written here rather than read from fixture/, which core does
    // not ship and therefore cannot reach once packaged
    let file = SourcePath::new(String::from("/project/lib.rs"));
    let sources = InMemorySourceTree::new().with_file("/project/lib.rs", DUPLICATED);
    let config = Config::default().with_root(SourcePath::new(String::from("/project")));

    // Act
    let result = Analysis::analyze(
        &RustAnalyzer::new(),
        &sources,
        &[file],
        &config,
        &IgnoreFile::default(),
        &BaselineFilter::none(),
    );

    // Assert
    assert_eq!(result.stats().total_code_units(), 2);
    assert_eq!(result.exact_groups().len(), 1);
    assert_eq!(result.exact_groups()[0].members().len(), 2);
}

#[test]
fn analyze_units_over_no_units_reports_nothing_duplicated() {
    // Arrange
    let config = Config::default();

    // Act
    let result = Analysis::analyze_units(
        &[],
        Vec::new(),
        &config,
        &IgnoreFile::default(),
        &BaselineFilter::none(),
    );

    // Assert
    assert_eq!(result.stats().total_code_units(), 0);
    assert!(result.exact_groups().is_empty());
}

#[test]
fn analyze_with_a_baseline_counts_the_groups_it_set_aside() {
    // Arrange
    let config = Config::default();
    let unrecorded = analysis_of(DUPLICATED_TWICE, &config, &BaselineFilter::none());
    let baseline = baseline_recording(&[(BaselineKind::Exact, &unrecorded.exact_groups()[0])]);

    // Act
    let result = analysis_of(DUPLICATED_TWICE, &config, &baseline);

    // Assert
    assert_eq!(unrecorded.exact_groups().len(), 2);
    assert_eq!(result.exact_groups().len(), 1);
    assert_eq!(result.stats().baseline_suppressed(), Some(1));
}

#[test]
fn analyze_with_tests_excluded_leaves_out_the_duplication_in_test_code() {
    // Arrange
    let config = Config::default().with_exclude_tests(true);

    // Act
    let result = analysis_of(DUPLICATED_IN_TESTS, &config, &BaselineFilter::none());

    // Assert
    assert!(result.exact_groups().is_empty());
    assert_eq!(result.stats().total_code_units(), 0);
}

#[test]
fn completely_different_trees_score_low() {
    // Arrange & Act
    let score = fn_body_similarity(
        "fn foo(x: i32) -> i32 { x + 1 }",
        "fn bar(x: bool) { if x { loop { break; } } }",
    );

    // Assert
    assert!(score < 0.3);
}

#[test]
fn compute_stats_counts_units_and_duplicate_lines() {
    // Arrange & Act
    let units = make_units(
        r"
        fn a(x: i32) -> i32 { x + 1 }
        fn b(y: i32) -> i32 { y + 1 }
        fn c(x: i32) -> i32 { x * 2 }
        ",
    );
    let exact = DuplicateGroup::group_exact_duplicates(&units);
    let stats = DuplicateGroup::compute_stats(&units, &exact, &[]);

    // Assert
    assert_eq!(stats.total_code_units(), 3);
    assert_eq!(stats.exact_duplicate_groups(), 1);
    assert_eq!(stats.exact_duplicate_units(), 2);
    assert!(stats.total_lines() > 0);
}

#[test]
fn different_functions_different_fingerprint() {
    // Arrange & Act
    let code1 = "fn foo(x: i32) -> i32 { x + 1 }";
    let code2 = "fn foo(x: i32) -> i32 { x * 2 }";
    let f1 = parse_fn(code1);
    let f2 = parse_fn(code2);
    let normalized_body1 = NormalizationContext::normalize_item_fn(&f1);
    let sig1 = normalized_body1.signature;
    let body1 = normalized_body1.body;
    let normalized_body2 = NormalizationContext::normalize_item_fn(&f2);
    let sig2 = normalized_body2.signature;
    let body2 = normalized_body2.body;
    let fp1 = Fingerprint::from_sig_and_body(&sig1, &body1);
    let fp2 = Fingerprint::from_sig_and_body(&sig2, &body2);

    // Assert
    assert_ne!(fp1, fp2);
}

#[test]
fn different_macro_names_score_zero() {
    // Arrange & Act
    let score = expr_similarity("println!(\"hello\")", "eprintln!(\"hello\")");

    // Assert
    assert!(score < f64::EPSILON);
}

#[test]
fn duplicate_group_has_fingerprint() {
    // Arrange & Act
    let units = make_units(
        r"
        fn a(x: i32) -> i32 { x + 1 }
        fn b(y: i32) -> i32 { y + 1 }
        ",
    );
    let groups = DuplicateGroup::group_exact_duplicates(&units);

    // Assert
    assert_eq!(groups.len(), 1);
    assert_ne!(groups[0].fingerprint().value(), 0);
}

#[test]
fn empty_trees_score_one() {
    // Arrange & Act
    let score = fn_body_similarity("fn foo() {}", "fn bar() {}");

    // Assert
    assert!((score - 1.0).abs() < f64::EPSILON);
}

#[test]
fn exact_duplicates_grouped() {
    // Arrange & Act
    let units = make_units(
        r"
        fn foo(x: i32) -> i32 {
            let y = x + 1;
            y * 2
        }
        fn bar(a: i32) -> i32 {
            let b = a + 1;
            b * 2
        }
        fn unique(x: i32) -> i32 {
            x * x * x
        }
        ",
    );
    let groups = DuplicateGroup::group_exact_duplicates(&units);

    // Assert
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0].members().len(), 2);
    assert!((groups[0].similarity() - 1.0).abs() < f64::EPSILON);
}

#[test]
fn exact_groups_sorted_by_size() {
    // Arrange & Act
    let units = make_units(
        r"
        fn a1(x: i32) -> i32 { x + 1 }
        fn a2(y: i32) -> i32 { y + 1 }
        fn a3(z: i32) -> i32 { z + 1 }
        fn b1(x: i32) -> i32 { x * 2 }
        fn b2(y: i32) -> i32 { y * 2 }
        ",
    );
    let groups = DuplicateGroup::group_exact_duplicates(&units);

    // Assert
    assert_eq!(groups.len(), 2);
    assert!(groups[0].members().len() >= groups[1].members().len());
}

#[test]
fn extracts_bare_loop_bodies() {
    // Arrange & Act
    let body = parse_and_extract_body(
        "fn foo(x: i32) -> i32 { let mut i = 0; loop { i += 1; if i > x { break i; } } }",
    );
    let subs = SubUnitExtractor::new(1).extract(&body);
    let loops: Vec<_> = subs
        .iter()
        .filter(|s| *s.kind() == CodeUnitKind::LoopBody)
        .collect();

    // Assert
    assert_eq!(loops.len(), 1);
    assert_eq!(loops[0].description(), "loop body");
}

#[test]
fn extracts_closure_bodies() {
    // Arrange & Act
    let body = parse_and_extract_body(
        r"fn foo(data: Vec<i32>) -> Vec<i32> {
            data.iter().map(|x| {
                let y = x + 1;
                let z = y * 2;
                z
            }).collect()
        }",
    );
    let subs = SubUnitExtractor::new(1).extract(&body);
    let closures = subs
        .iter()
        .filter(|s| *s.kind() == CodeUnitKind::Block && s.description() == "closure body")
        .count();

    // Assert
    assert_eq!(closures, 1);
}

#[test]
fn extracts_if_branches() {
    // Arrange & Act
    let body = parse_and_extract_body(
        "fn foo(x: i32) -> i32 { if x > 0 { let y = x + 1; y * 2 } else { let z = x - 1; z * 3 } }",
    );
    let subs = SubUnitExtractor::new(1).extract(&body);
    let if_branches = subs
        .iter()
        .filter(|s| *s.kind() == CodeUnitKind::IfBranch)
        .count();

    // Assert
    assert_eq!(if_branches, 2);
}

#[test]
fn extracts_loop_bodies() {
    // Arrange & Act
    let body =
        parse_and_extract_body("fn foo(x: i32) { for i in 0..10 { let y = i + x; let _ = y; } }");
    let subs = SubUnitExtractor::new(1).extract(&body);
    let loops = subs
        .iter()
        .filter(|s| *s.kind() == CodeUnitKind::LoopBody)
        .count();

    // Assert
    assert_eq!(loops, 1);
}

#[test]
fn extracts_match_arms() {
    // Arrange & Act
    let body = parse_and_extract_body(
        r"fn foo(x: i32) -> i32 {
            match x {
                0 => { let a = 1; a + 1 },
                1 => { let b = 2; b + 2 },
                _ => { let c = 3; c + 3 },
            }
        }",
    );
    let subs = SubUnitExtractor::new(1).extract(&body);
    let match_arms = subs
        .iter()
        .filter(|s| *s.kind() == CodeUnitKind::MatchArm)
        .count();

    // Assert
    assert_eq!(match_arms, 3);
}

#[test]
fn extracts_while_loop_bodies() {
    // Arrange & Act
    let body = parse_and_extract_body(
        "fn foo(x: i32) { let mut i = 0; while i < x { let y = i + 1; i = y; } }",
    );
    let subs = SubUnitExtractor::new(1).extract(&body);
    let loops: Vec<_> = subs
        .iter()
        .filter(|s| *s.kind() == CodeUnitKind::LoopBody)
        .collect();

    // Assert
    assert_eq!(loops.len(), 1);
    assert_eq!(loops[0].description(), "while body");
}

#[test]
fn fingerprint_discriminates_operators() {
    // Arrange & Act
    let code1 = "fn f(x: i32) -> i32 { x + 1 }";
    let code2 = "fn f(x: i32) -> i32 { x - 1 }";
    let f1 = parse_fn(code1);
    let f2 = parse_fn(code2);
    let normalized_b1 = NormalizationContext::normalize_item_fn(&f1);
    let s1 = normalized_b1.signature;
    let b1 = normalized_b1.body;
    let normalized_b2 = NormalizationContext::normalize_item_fn(&f2);
    let s2 = normalized_b2.signature;
    let b2 = normalized_b2.body;

    // Assert
    assert_ne!(
        Fingerprint::from_sig_and_body(&s1, &b1),
        Fingerprint::from_sig_and_body(&s2, &b2)
    );
}

#[test]
fn fingerprint_from_node() {
    // Arrange & Act
    let expr = parse_expr("x + 1");
    let mut ctx = NormalizationContext::new();
    let node = ctx.normalize_expr(&expr);
    let fp = Fingerprint::from_node(&node);

    // Assert
    assert_ne!(fp.value(), 0);
}

#[test]
fn fingerprint_ignores_variable_names() {
    // Arrange & Act
    let code1 = "fn compute(value: i32) -> i32 { value * value + value }";
    let code2 = "fn calculate(num: i32) -> i32 { num * num + num }";
    let f1 = parse_fn(code1);
    let f2 = parse_fn(code2);
    let normalized_b1 = NormalizationContext::normalize_item_fn(&f1);
    let s1 = normalized_b1.signature;
    let b1 = normalized_b1.body;
    let normalized_b2 = NormalizationContext::normalize_item_fn(&f2);
    let s2 = normalized_b2.signature;
    let b2 = normalized_b2.body;

    // Assert
    assert_eq!(
        Fingerprint::from_sig_and_body(&s1, &b1),
        Fingerprint::from_sig_and_body(&s2, &b2)
    );
}

#[test]
fn fingerprint_of_the_same_function_is_stable() {
    // Arrange & Act
    let code = "fn foo(x: i32) -> i32 { x + 1 }";
    let f = parse_fn(code);
    let normalized_body1 = NormalizationContext::normalize_item_fn(&f);
    let sig1 = normalized_body1.signature;
    let body1 = normalized_body1.body;
    let normalized_body2 = NormalizationContext::normalize_item_fn(&f);
    let sig2 = normalized_body2.signature;
    let body2 = normalized_body2.body;
    let fp1 = Fingerprint::from_sig_and_body(&sig1, &body1);
    let fp2 = Fingerprint::from_sig_and_body(&sig2, &body2);

    // Assert
    assert_eq!(fp1, fp2);
}

#[test]
fn identical_branches_from_different_functions_match() {
    // Arrange & Act
    let body1 = parse_and_extract_body(
        "fn foo(unused: i32, x: i32) -> i32 { if x > 0 { let y = x + 1; y * 2 } else { x } }",
    );
    let body2 = parse_and_extract_body(
        "fn bar(a: i32) -> i32 { if a > 0 { let b = a + 1; b * 2 } else { a } }",
    );

    let subs1 = SubUnitExtractor::new(1).extract(&body1);
    let subs2 = SubUnitExtractor::new(1).extract(&body2);

    let then1 = subs1
        .iter()
        .find(|s| s.description() == "if-then branch")
        .unwrap();
    let then2 = subs2
        .iter()
        .find(|s| s.description() == "if-then branch")
        .unwrap();

    // Assert
    assert_eq!(then1.node(), then2.node());
}

#[test]
fn identical_functions_same_fingerprint() {
    // Arrange & Act
    let code1 = "fn foo(x: i32) -> i32 { x + 1 }";
    let code2 = "fn bar(a: i32) -> i32 { a + 1 }";
    let f1 = parse_fn(code1);
    let f2 = parse_fn(code2);
    let normalized_body1 = NormalizationContext::normalize_item_fn(&f1);
    let sig1 = normalized_body1.signature;
    let body1 = normalized_body1.body;
    let normalized_body2 = NormalizationContext::normalize_item_fn(&f2);
    let sig2 = normalized_body2.signature;
    let body2 = normalized_body2.body;
    let fp1 = Fingerprint::from_sig_and_body(&sig1, &body1);
    let fp2 = Fingerprint::from_sig_and_body(&sig2, &body2);

    // Assert
    assert_eq!(fp1, fp2);
}

#[test]
fn identical_trees_score_one() {
    // Arrange & Act
    let score = fn_body_similarity(
        "fn foo(x: i32) -> i32 { x + 1 }",
        "fn bar(a: i32) -> i32 { a + 1 }",
    );

    // Assert
    assert!((score - 1.0).abs() < f64::EPSILON);
}

#[test]
fn if_vs_match_low_similarity() {
    // Arrange & Act
    let score = expr_similarity(
        "if x > 0 { x } else { -x }",
        "match x > 0 { true => x, false => -x }",
    );

    // Assert
    assert!(score < 0.5);
}

#[test]
fn let_else_diverge_blocks_differ() {
    // Arrange & Act
    // Two functions with same init but different diverge blocks should NOT be exact duplicates
    let f1 = parse_fn("fn foo(x: Option<i32>) -> i32 { let Some(v) = x else { return 0; }; v }");
    let f2 = parse_fn("fn bar(x: Option<i32>) -> i32 { let Some(v) = x else { panic!(); }; v }");
    let normalized_body1 = NormalizationContext::normalize_item_fn(&f1);
    let sig1 = normalized_body1.signature;
    let body1 = normalized_body1.body;
    let normalized_body2 = NormalizationContext::normalize_item_fn(&f2);
    let sig2 = normalized_body2.signature;
    let body2 = normalized_body2.body;
    let fp1 = Fingerprint::from_sig_and_body(&sig1, &body1);
    let fp2 = Fingerprint::from_sig_and_body(&sig2, &body2);

    // Assert
    assert_ne!(
        fp1, fp2,
        "different let-else diverge blocks should produce different fingerprints"
    );
}

#[test]
fn let_else_same_diverge_blocks_match() {
    // Arrange & Act
    // Two functions with identical structure including diverge block should match
    let f1 = parse_fn("fn foo(x: Option<i32>) -> i32 { let Some(v) = x else { return 0; }; v }");
    let f2 = parse_fn("fn bar(y: Option<i32>) -> i32 { let Some(w) = y else { return 0; }; w }");
    let normalized_body1 = NormalizationContext::normalize_item_fn(&f1);
    let sig1 = normalized_body1.signature;
    let body1 = normalized_body1.body;
    let normalized_body2 = NormalizationContext::normalize_item_fn(&f2);
    let sig2 = normalized_body2.signature;
    let body2 = normalized_body2.body;
    let fp1 = Fingerprint::from_sig_and_body(&sig1, &body1);
    let fp2 = Fingerprint::from_sig_and_body(&sig2, &body2);

    // Assert
    assert_eq!(
        fp1, fp2,
        "identical let-else structures with renamed vars should match"
    );
}

#[test]
fn method_call_similarity() {
    // Arrange & Act
    let score = expr_similarity("x.foo(y, z)", "a.foo(b, c)");

    // Assert
    assert!((score - 1.0).abs() < f64::EPSILON);
}

#[test]
fn multiple_exact_groups() {
    // Arrange & Act
    let units = make_units(
        r"
        fn a1(x: i32) -> i32 { x + 1 }
        fn a2(y: i32) -> i32 { y + 1 }
        fn b1(x: i32) -> i32 { x * 2 }
        fn b2(y: i32) -> i32 { y * 2 }
        ",
    );
    let groups = DuplicateGroup::group_exact_duplicates(&units);

    // Assert
    assert_eq!(groups.len(), 2);
}

#[test]
fn near_duplicate_complex_fn() {
    // Arrange & Act
    let score = fn_body_similarity(
        r"
        fn process(data: Vec<i32>) -> i32 {
            let mut sum = 0;
            for item in data.iter() {
                if *item > 0 {
                    sum += *item;
                }
            }
            sum
        }
        ",
        r"
        fn compute(values: Vec<i32>) -> i32 {
            let mut total = 0;
            for val in values.iter() {
                if *val > 0 {
                    total += *val;
                }
            }
            total
        }
        ",
    );

    // Assert
    assert!((score - 1.0).abs() < f64::EPSILON);
}

#[test]
fn near_duplicates_exclude_exact() {
    // Arrange & Act
    let units = make_units(
        r"
        fn a(x: i32) -> i32 { x + 1 }
        fn b(y: i32) -> i32 { y + 1 }
        ",
    );
    let exact = DuplicateGroup::group_exact_duplicates(&units);
    let exact_fps: Vec<_> = exact
        .iter()
        .map(dry4rust::detection::groups::duplicate_group::DuplicateGroup::fingerprint)
        .collect();
    let near = NearDuplicateFinder::new(0.7).find(&units, &exact_fps);

    // Assert
    assert!(near.is_empty());
}

#[test]
fn near_duplicates_found() {
    // Arrange & Act
    let units = make_units(
        r"
        fn process(data: i32) -> i32 {
            let a = data + 1;
            let b = a * 2;
            let c = b - 3;
            a + b + c
        }
        fn compute(value: i32) -> i32 {
            let a = value + 1;
            let b = a * 2;
            let c = b - 4;
            a + b + c
        }
        ",
    );
    let exact = DuplicateGroup::group_exact_duplicates(&units);
    let exact_fps: Vec<_> = exact
        .iter()
        .map(dry4rust::detection::groups::duplicate_group::DuplicateGroup::fingerprint)
        .collect();
    let near = NearDuplicateFinder::new(0.7).find(&units, &exact_fps);

    // Assert
    assert!(exact.len() + near.len() >= 1);
}

#[test]
fn nested_structures_extracted_recursively() {
    // Arrange & Act
    let body = parse_and_extract_body(
        r"fn foo(x: i32) -> i32 {
            if x > 0 {
                for i in 0..x {
                    let y = i + 1;
                    let _ = y;
                }
                x
            } else {
                x
            }
        }",
    );
    let subs = SubUnitExtractor::new(1).extract(&body);
    let if_branches = subs
        .iter()
        .filter(|s| *s.kind() == CodeUnitKind::IfBranch)
        .count();
    let loops = subs
        .iter()
        .filter(|s| *s.kind() == CodeUnitKind::LoopBody)
        .count();

    // Assert
    assert_eq!(if_branches, 2);
    assert_eq!(loops, 1);
}

#[test]
fn new_keeps_the_groups_the_warnings_and_every_fingerprint() {
    // Arrange
    let fingerprint = Fingerprint::from_node(&NormalizedNode::leaf(NodeKind::Opaque));
    let near = DuplicateGroup::new(fingerprint, vec![], 0.9);

    // Act
    let analysis = Analysis::new(
        DuplicationStats::default(),
        vec![],
        vec![near],
        vec![],
        vec![],
        vec![String::from("could not parse src/broken.rs")],
        BTreeSet::from([fingerprint]),
    );

    // Assert
    assert_eq!(analysis.near_groups().len(), 1);
    assert_eq!(analysis.warnings(), ["could not parse src/broken.rs"]);
    assert!(analysis.all_fingerprints().contains(&fingerprint));
}

#[test]
fn no_duplicates_no_groups() {
    // Arrange & Act
    let units = make_units(
        r"
        fn add(x: i32) -> i32 { x + 1 }
        fn mul(x: i32) -> i32 { x * 2 }
        fn sub(x: i32) -> i32 { x - 3 }
        ",
    );
    let groups = DuplicateGroup::group_exact_duplicates(&units);

    // Assert
    assert!(groups.is_empty());
}

#[test]
fn record_baseline_orders_entries_by_kind_then_fingerprint() {
    // Arrange -- out of order in both dimensions at once
    let result = result_with(
        vec![group(0x22, &["b"]), group(0x11, &["a"])],
        vec![group(0x33, &["c"])],
        vec![group(0x44, &["d"])],
        vec![group(0x55, &["e"])],
    );

    // Act
    let recorded = result.record_baseline();

    // Assert
    let order: Vec<_> = recorded
        .entries()
        .iter()
        .map(|entry| (entry.kind(), entry.fingerprint()))
        .collect();
    assert_eq!(
        order,
        vec![
            (BaselineKind::Exact, "0000000000000011"),
            (BaselineKind::Exact, "0000000000000022"),
            (BaselineKind::Near, "0000000000000033"),
            (BaselineKind::SubExact, "0000000000000044"),
            (BaselineKind::SubNear, "0000000000000055"),
        ]
    );
}

#[test]
fn respects_min_node_count() {
    // Arrange & Act
    let body =
        parse_and_extract_body("fn foo(x: i32) -> i32 { if x > 0 { x + 1 } else { x - 1 } }");
    let subs_low = SubUnitExtractor::new(1).extract(&body);
    let subs_high = SubUnitExtractor::new(100).extract(&body);

    // Assert
    assert!(!subs_low.is_empty());
    assert!(subs_high.is_empty());
}

#[test]
fn same_macro_different_arg_count_partial_similarity() {
    // Arrange & Act
    let score = expr_similarity("println!(\"a\")", "println!(\"a\", \"b\")");

    // Assert
    assert!(score > 0.0);
    assert!(score < 1.0);
}

#[test]
fn same_macro_same_args_score_one() {
    // Arrange & Act
    let score = expr_similarity("println!(\"hello\")", "println!(\"world\")");

    // Assert
    assert!((score - 1.0).abs() < f64::EPSILON);
}

#[test]
fn similarity_is_symmetric() {
    // Arrange & Act
    let score1 = fn_body_similarity(
        "fn foo(x: i32) -> i32 { x + 1 }",
        "fn bar(x: i32) -> i32 { x * 2 + 1 }",
    );
    let score2 = fn_body_similarity(
        "fn bar(x: i32) -> i32 { x * 2 + 1 }",
        "fn foo(x: i32) -> i32 { x + 1 }",
    );

    // Assert
    assert!((score1 - score2).abs() < f64::EPSILON);
}

#[test]
fn similarity_score_for_alpha_equivalent_closures_is_one() {
    // Arrange & Act
    let score = expr_similarity("|x| x + 1", "|y| y + 1");

    // Assert
    assert!((score - 1.0).abs() < f64::EPSILON);
}

#[test]
fn simple_expr_different_op() {
    // Arrange & Act
    let score = expr_similarity("x + 1", "x - 1");

    // Assert
    assert!(score > 0.5);
    assert!(score < 1.0);
}

#[test]
fn simple_expr_identical() {
    // Arrange & Act
    let score = expr_similarity("x + 1", "y + 1");

    // Assert
    assert!((score - 1.0).abs() < f64::EPSILON);
}

#[test]
fn single_expression_difference_high_score() {
    // Arrange & Act
    let score = fn_body_similarity(
        "fn foo(x: i32) -> i32 { let a = x + 1; let b = a * 2; a + b }",
        "fn bar(x: i32) -> i32 { let a = x + 1; let b = a * 3; a + b }",
    );

    // Assert
    assert!(score > 0.8);
}

#[test]
fn single_unit_no_groups() {
    // Arrange & Act
    let units = make_units("fn solo(x: i32) -> i32 { x + 1 }");
    let groups = DuplicateGroup::group_exact_duplicates(&units);

    // Assert
    assert!(groups.is_empty());
}

#[test]
fn stats_includes_line_counts() {
    // Arrange & Act
    let units = make_units(
        r"
        fn foo(x: i32) -> i32 {
            let y = x + 1;
            y * 2
        }
        fn bar(a: i32) -> i32 {
            let b = a + 1;
            b * 2
        }
        ",
    );
    let exact = DuplicateGroup::group_exact_duplicates(&units);
    let stats = DuplicateGroup::compute_stats(&units, &exact, &[]);

    // Assert
    assert!(stats.exact_duplicate_lines() > 0);
    assert_eq!(stats.near_duplicate_lines(), 0);
}

#[test]
fn stats_total_lines_computed() {
    // Arrange & Act
    let units = make_units(
        r"
        fn foo(x: i32) -> i32 {
            let y = x + 1;
            y * 2
        }
        fn bar(a: i32) -> i32 {
            let b = a + 1;
            b * 2
        }
        ",
    );
    let stats = DuplicateGroup::compute_stats(&units, &[], &[]);

    // Assert
    assert!(stats.total_lines() > 0);
}

#[test]
fn stats_with_near_duplicates() {
    // Arrange & Act
    let units = make_units(
        r"
        fn a(x: i32) -> i32 { x + 1 }
        fn b(y: i32) -> i32 { y * 2 }
        ",
    );
    let composite_fp = Fingerprint::from_fingerprints(&[Fingerprint::from_node(
        &NormalizedNode::leaf(NodeKind::Opaque),
    )]);
    let near_group = DuplicateGroup::new(composite_fp, vec![], 0.85);
    let stats = DuplicateGroup::compute_stats(&units, &[], &[near_group]);

    // Assert
    assert_eq!(stats.total_code_units(), units.len());
    assert_eq!(stats.near_duplicate_groups(), 1);
}

#[test]
fn structural_difference_low_score() {
    // Arrange & Act
    let score = fn_body_similarity(
        "fn foo(x: i32) -> i32 { x + 1 }",
        "fn bar(x: i32) -> i32 { if x > 0 { x + 1 } else { x - 1 } }",
    );

    // Assert
    assert!(score < 0.7);
}

#[test]
fn sub_units_are_reindexed() {
    // Arrange & Act
    let body = parse_and_extract_body(
        "fn foo(a: i32, b: i32, c: i32) -> i32 { if c > 0 { let d = c + 1; d } else { c } }",
    );
    let subs = SubUnitExtractor::new(1).extract(&body);
    let then_branch = subs
        .iter()
        .find(|s| s.description() == "if-then branch")
        .unwrap();

    let mut ctx = NormalizationContext::new();
    let fresh_expr = ctx.normalize_expr(&parse_str::<Expr>("{ let d = c + 1; d }").unwrap());
    let reindexed_fresh = PlaceholderReindexer::reindex_placeholders(&fresh_expr);

    // Assert
    assert_eq!(*then_branch.node(), reindexed_fresh);
}
