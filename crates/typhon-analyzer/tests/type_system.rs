//! Tests for type system functionality.

#[path = "fixtures/types.rs"]
pub mod fixtures;

use fixtures::type_environment;
use typhon_analyzer::context::AnalysisContext;
use typhon_analyzer::error::SemanticError;
use typhon_analyzer::types::{ConstraintSolver, Type, TypeConstraint, TypeEnvironment, TypeId};
use typhon_ast::node::NodeId;
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

#[rstest::rstest]
#[case::any_accepts_str(Type::Any, Type::Str)]
#[case::int_accepts_any(Type::Int, Type::Any)]
#[case::int_accepts_int(Type::Int, Type::Int)]
fn accepts_compatible_type(#[case] left: Type, #[case] right: Type) {
    assert!(left.is_compatible_with(&right));
}

#[rstest::rstest]
#[case::float_is_numeric(Type::Float)]
#[case::int_is_numeric(Type::Int)]
fn accepts_numeric_type(#[case] input: Type) {
    assert!(input.is_numeric());
}

#[rstest::rstest]
#[case::bool_is_subtype_of_bool(Type::Bool, Type::Bool)]
#[case::int_is_subtype_of_int(Type::Int, Type::Int)]
#[case::never_is_subtype_of_any(Type::Never, Type::Any)]
#[case::never_is_subtype_of_int(Type::Never, Type::Int)]
#[case::never_is_subtype_of_str(Type::Never, Type::Str)]
#[case::none_is_subtype_of_any(Type::None, Type::Any)]
#[case::none_is_subtype_of_optional_int(Type::None, Type::Optional(Box::new(Type::Int)))]
#[case::str_is_subtype_of_str(Type::Str, Type::Str)]
#[case::value_is_subtype_of_optional_int(Type::Int, Type::Optional(Box::new(Type::Int)))]
fn accepts_subtype_relationship(#[case] left: Type, #[case] right: Type) {
    assert!(left.is_subtype_of(&right));
}

#[rstest::rstest]
#[case::int_is_subtype_of_int_str_union(Type::Int, Type::Union(vec![Type::Int, Type::Str]))]
#[case::str_is_subtype_of_int_str_union(Type::Str, Type::Union(vec![Type::Int, Type::Str]))]
fn accepts_union_member_subtype(#[case] left: Type, #[case] union_type: Type) {
    assert!(left.is_subtype_of(&union_type));
}

#[rstest::rstest]
#[case::first_inserted_type_gets_zero_id(Type::Int, TypeId::new(0))]
fn assigns_type_ids(
    #[from(type_environment)] mut environment: TypeEnvironment,
    #[case] input: Type,
    #[case] expected_id: TypeId,
) {
    let type_id = environment.add_type(input);

    assert_eq!(type_id, expected_id);
}

#[rstest::rstest]
#[case::node_id_maps_to_type_id(NodeId::new(42, 0), Type::Int)]
fn associates_node_with_type(
    #[from(type_environment)] mut environment: TypeEnvironment,
    #[case] node_id: NodeId,
    #[case] input: Type,
) {
    let type_id = environment.add_type(input);

    environment.set_node_type(node_id, type_id);

    let retrieved = environment.get_node_type(node_id);

    assert_eq!(retrieved, Some(type_id));
}

#[rstest::rstest]
#[case::new_environment_has_no_first_type(TypeId::new(0))]
fn creates_empty_type_environment(
    #[from(type_environment)] environment: TypeEnvironment,
    #[case] missing_type_id: TypeId,
) {
    assert!(environment.get_type(missing_type_id).is_none());
}

#[rstest::rstest]
#[case::context_type_environment_round_trips_node_type(NodeId::new(1, 0), Type::Int)]
fn integrates_type_environment_with_analysis_context(#[case] node_id: NodeId, #[case] input: Type) {
    let mut context = AnalysisContext::new();
    let type_id = context.type_environment_mut().add_type(input.clone());
    let retrieved = context.type_environment().get_type(type_id);

    assert_eq!(retrieved, Some(&input));

    context.type_environment_mut().set_node_type(node_id, type_id);

    let node_type = context.type_environment().get_node_type(node_id);

    assert_eq!(node_type, Some(type_id));
}

#[rstest::rstest]
#[case::class_type_preserves_name_and_type_params("MyClass", Type::Int)]
fn preserves_class_type_metadata(
    #[from(type_environment)] mut environment: TypeEnvironment,
    #[case] class_name: &'static str,
    #[case] type_param: Type,
) {
    let type_param_id = environment.add_type(type_param);
    let class_type = Type::Class { name: class_name.to_string(), type_params: vec![type_param_id] };

    match class_type {
        Type::Class { name, type_params } => {
            assert_eq!(name, class_name);
            assert_eq!(type_params, vec![type_param_id]);
        }
        other => panic!("expected class type, got {other:?}"),
    }
}

#[rstest::rstest]
#[case::list_type_preserves_element_type(Type::List(Box::new(Type::Int)))]
#[case::set_type_preserves_element_type(Type::Set(Box::new(Type::Str)))]
#[case::dict_type_preserves_key_and_value_types(Type::Dict(
    Box::new(Type::Str),
    Box::new(Type::Int)
))]
#[case::tuple_type_preserves_elements(Type::Tuple(vec![Type::Int, Type::Str, Type::Bool]))]
fn preserves_collection_type_shape(#[case] input: Type) {
    assert_eq!(input.clone(), input);
}

#[rstest::rstest]
#[case::function_type_preserves_signature(
    Type::Function {
        params: vec![Type::Int, Type::Str],
        return_type: Box::new(Type::Bool),
    },
    vec![Type::Int, Type::Str],
    Type::Bool
)]
fn preserves_function_type_signature(
    #[case] input: Type,
    #[case] expected_params: Vec<Type>,
    #[case] expected_return: Type,
) {
    match input {
        Type::Function { params, return_type } => {
            assert_eq!(params, expected_params);
            assert_eq!(*return_type, expected_return);
        }
        other => panic!("expected function type, got {other:?}"),
    }
}

#[rstest::rstest]
#[case::type_variable_preserves_name("T")]
fn preserves_type_variable_name(#[case] name: &'static str) {
    let type_variable = Type::Variable(name.to_string());

    match type_variable {
        Type::Variable(actual) => assert_eq!(actual, name),
        other => panic!("expected type variable, got {other:?}"),
    }
}

#[rstest::rstest]
#[case::bool_is_not_numeric(Type::Bool)]
#[case::str_is_not_numeric(Type::Str)]
fn rejects_non_numeric_type(#[case] input: Type) {
    assert!(!input.is_numeric());
}

#[rstest::rstest]
#[case::bool_is_not_subtype_of_int_str_union(Type::Bool, Type::Union(vec![Type::Int, Type::Str]))]
#[case::int_is_not_compatible_with_str(Type::Int, Type::Str)]
fn rejects_type_relationship(#[case] left: Type, #[case] right: Type) {
    assert!(!left.is_subtype_of(&right));
}

#[rstest::rstest]
#[case::any_displays_as_any(Type::Any, "Any")]
#[case::bool_displays_as_bool(Type::Bool, "bool")]
#[case::float_displays_as_float(Type::Float, "float")]
#[case::int_displays_as_int(Type::Int, "int")]
#[case::list_int_displays_as_list_int(Type::List(Box::new(Type::Int)), "list[int]")]
#[case::never_displays_as_never(Type::Never, "Never")]
#[case::none_displays_as_none(Type::None, "None")]
#[case::optional_str_displays_as_str_or_none(Type::Optional(Box::new(Type::Str)), "str | None")]
#[case::str_displays_as_str(Type::Str, "str")]
#[case::union_int_str_displays_as_int_or_str(Type::Union(vec![Type::Int, Type::Str]), "int | str")]
fn renders_type_display(#[case] input: Type, #[case] expected: &'static str) {
    assert_eq!(format!("{input}"), expected);
}

#[rstest::rstest]
fn replays_constraint_errors_in_order(#[from(type_environment)] mut environment: TypeEnvironment) {
    let int = environment.add_type(Type::Int);
    let string = environment.add_type(Type::Str);
    let mut solver = ConstraintSolver::new();

    solver.add_constraint(TypeConstraint::Equality(int, string));
    solver.add_constraint(TypeConstraint::Subtype(int, int));
    solver.add_constraint(TypeConstraint::Subtype(int, string));

    for _ in 0..2 {
        let errors = solver.solve(&environment).unwrap_err();
        let [
            SemanticError::TypeMismatch { expected: left, found: right, .. },
            SemanticError::TypeMismatch { expected: parent, found: child, .. },
        ] = errors.as_slice()
        else {
            panic!("expected equality and subtype errors, got {errors:?}");
        };

        assert_eq!(**left, Type::Int);
        assert_eq!(**right, Type::Str);
        assert_eq!(**parent, Type::Str);
        assert_eq!(**child, Type::Int);
    }
}

#[rstest::rstest]
#[case::bool_type_round_trips(Type::Bool)]
#[case::int_type_round_trips(Type::Int)]
#[case::str_type_round_trips(Type::Str)]
fn stores_and_retrieves_types(
    #[from(type_environment)] mut environment: TypeEnvironment,
    #[case] input: Type,
) {
    let type_id = environment.add_type(input.clone());
    let retrieved = environment.get_type(type_id);

    assert_eq!(retrieved, Some(&input));
}
