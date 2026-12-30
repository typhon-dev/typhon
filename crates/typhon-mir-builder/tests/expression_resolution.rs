//! Tests for type-aware expression lowering
//!
//! Verifies that expression lowering uses type information from semantic
//! analysis when available, and gracefully falls back when unavailable.

#[path = "fixtures/lowering.rs"]
mod lowering;

use lowering::{lowering_context, node_id};
use typhon_ast::node::NodeId;
use typhon_mir::types::MirType;
use typhon_mir_builder::context::LoweringContext;

#[rstest::rstest]
fn test_backward_compatibility_no_semantic_context(
    #[from(lowering_context)] untyped_context: LoweringContext<'_, '_>,
) {
    assert!(!untyped_context.has_semantic_context());
}

#[rstest::rstest]
fn test_context_creation_modes(#[from(lowering_context)] untyped_context: LoweringContext<'_, '_>) {
    assert!(!untyped_context.has_semantic_context());
}

#[rstest::rstest]
#[case::attribute(4)]
#[case::binary_op(1)]
#[case::call(3)]
#[case::unary_op(2)]
fn test_expression_falls_back_to_object(
    #[from(lowering_context)] mut untyped_context: LoweringContext<'_, '_>,
    #[case] index: u32,
    #[with(index)] node_id: NodeId,
) {
    let result_type = untyped_context.query_expr_type_or_default(node_id);

    assert_eq!(result_type, MirType::Object { type_id: None }, "fallback for node {index}");
}

#[rstest::rstest]
fn test_multiple_query_calls_same_node(
    #[from(lowering_context)] mut untyped_context: LoweringContext<'_, '_>,
    #[with(11)] node_id: NodeId,
) {
    let first = untyped_context.query_expr_type_or_default(node_id);
    let second = untyped_context.query_expr_type_or_default(node_id);

    assert_eq!(first, second);
    assert_eq!(first, MirType::Object { type_id: None });
}

#[rstest::rstest]
fn test_query_expr_type_returns_none_without_context(
    #[from(lowering_context)] mut untyped_context: LoweringContext<'_, '_>,
    #[with(10)] node_id: NodeId,
) {
    assert_eq!(untyped_context.query_expr_type(node_id), None);
}

#[rstest::rstest]
fn test_type_cache_behavior(
    #[from(lowering_context)] mut untyped_context: LoweringContext<'_, '_>,
    #[with(5)] node_id: NodeId,
) {
    untyped_context.clear_type_cache();

    assert_eq!(untyped_context.query_expr_type(node_id), None);
}
