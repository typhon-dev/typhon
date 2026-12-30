//! Tests for escape analysis.
#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{OptimizationFixture, optimization};
use typhon_mir::instr::{LocalId, MirInstr, MirOp, Terminator, ValueId};
use typhon_mir::types::MirType;
use typhon_mir_optimizer::passes::{EscapeAnalysis, EscapeState};

#[rstest::rstest]
fn test_escape_via_call(optimization: OptimizationFixture) {
    // Create: object passed to external function
    let instrs = vec![
        // Allocate object (ValueId 0)
        MirInstr::value(ValueId(0), MirOp::AllocObject { type_id: 0, size: 16 }),
        // Load function to call (ValueId 1)
        MirInstr::value(ValueId(1), MirOp::LoadGlobal {
            name: "external_func".to_string(),
            ty: MirType::Function { params: vec![], return_type: Box::new(MirType::Void) },
        }),
        // Call function with object as argument
        MirInstr::effect(MirOp::Call {
            callee: ValueId(1),
            args: vec![ValueId(0)],
            ty: MirType::Void,
        }),
    ];
    let func = optimization.create_function_with_instrs_and_terminator(
        "test_call_escape",
        instrs,
        Terminator::Return(None),
    );
    let module = optimization.create_module_with_function(func);
    let mut analysis = EscapeAnalysis::new();

    analysis.analyze_module(&module).expect("escape analysis should succeed");

    // ValueId(0) is passed to function - should have ArgEscape
    let escape_state = analysis.get_escape_state(&module.functions[0].name, ValueId(0));

    assert!(
        matches!(escape_state, Some(EscapeState::ArgEscape | EscapeState::GlobalEscape)),
        "object passed to function should have ArgEscape or GlobalEscape, got {escape_state:?}"
    );
    assert!(
        !analysis.can_stack_allocate(&module.functions[0].name, ValueId(0)),
        "object passed to function should not be stack-allocatable"
    );
}

#[rstest::rstest]
fn test_escape_via_global(optimization: OptimizationFixture) {
    // Create: object stored in global variable
    let instrs = vec![
        // Allocate object (ValueId 0)
        MirInstr::value(ValueId(0), MirOp::AllocObject { type_id: 0, size: 16 }),
        // Store to global (causes escape)
        MirInstr::effect(MirOp::StoreGlobal { name: "global_var".to_string(), value: ValueId(0) }),
    ];
    let func = optimization.create_function_with_instrs_and_terminator(
        "test_global_escape",
        instrs,
        Terminator::Return(None),
    );
    let module = optimization.create_module_with_function(func);
    let mut analysis = EscapeAnalysis::new();

    analysis.analyze_module(&module).expect("escape analysis should succeed");

    // ValueId(0) is stored in global - should have GlobalEscape
    assert_eq!(
        analysis.get_escape_state(&module.functions[0].name, ValueId(0)),
        Some(EscapeState::GlobalEscape),
        "globally-stored object should have GlobalEscape"
    );
    assert!(
        !analysis.can_stack_allocate(&module.functions[0].name, ValueId(0)),
        "globally-stored object should not be stack-allocatable"
    );
}

#[rstest::rstest]
fn test_escape_via_return(optimization: OptimizationFixture) {
    // Create: object escapes through return value
    let instrs = vec![
        // Allocate object (ValueId 0)
        MirInstr::value(ValueId(0), MirOp::AllocObject { type_id: 0, size: 16 }),
    ];
    let func = optimization.create_function_with_instrs_and_terminator(
        "test_return_escape",
        instrs,
        Terminator::Return(Some(ValueId(0))),
    );
    let module = optimization.create_module_with_function(func);
    let mut analysis = EscapeAnalysis::new();

    analysis.analyze_module(&module).expect("escape analysis should succeed");

    // ValueId(0) is returned - should have ReturnEscape
    assert_eq!(
        analysis.get_escape_state(&module.functions[0].name, ValueId(0)),
        Some(EscapeState::ReturnEscape),
        "returned object should have ReturnEscape"
    );
    assert!(
        !analysis.can_stack_allocate(&module.functions[0].name, ValueId(0)),
        "returned object should not be stack-allocatable"
    );
}

#[rstest::rstest]
fn test_function_local_facts_reset_on_reanalysis(optimization: OptimizationFixture) {
    let id = ValueId(71);
    let allocation = MirInstr::value(id, MirOp::AllocObject { type_id: 0, size: 16 });
    let local = optimization.create_function_with_instrs("local", vec![allocation.clone()]);
    let mut returned = optimization.create_function_with_instrs_and_terminator(
        "returned",
        vec![allocation],
        Terminator::Return(Some(id)),
    );

    returned.return_type = MirType::Object { type_id: Some(0) };

    let mut module = optimization.create_module_with_function(returned);
    let mut analysis = EscapeAnalysis::new();

    module.functions.push(local);
    analysis.analyze_module(&module).unwrap();

    assert_eq!(analysis.get_escape_state("returned", id), Some(EscapeState::ReturnEscape));
    assert_eq!(analysis.get_escape_state("local", id), Some(EscapeState::NoEscape));
    assert!(analysis.can_stack_allocate("local", id));
    assert!(!analysis.can_stack_allocate("returned", id));

    module.functions.truncate(1);
    module.functions[0].return_type = MirType::Void;
    module.functions[0].blocks[0].terminator = Terminator::Return(None);
    analysis.analyze_module(&module).unwrap();

    assert_eq!(analysis.get_escape_state("returned", id), Some(EscapeState::NoEscape));
    assert_eq!(analysis.get_escape_state("local", id), None);
    assert!(!analysis.can_stack_allocate("local", id));
}

#[rstest::rstest]
fn test_no_escape_dead_store(optimization: OptimizationFixture) {
    // Create: object stored but never used
    let instrs = vec![
        // Allocate object (ValueId 0)
        MirInstr::value(ValueId(0), MirOp::AllocObject { type_id: 0, size: 16 }),
        // Store to local but never read (dead store)
        MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(0) }),
        // Do something else unrelated
        MirInstr::value(ValueId(71), MirOp::AllocObject { type_id: 1, size: 8 }),
    ];
    let func = optimization.create_function_with_instrs_and_terminator(
        "test_dead_store",
        instrs,
        Terminator::Return(None),
    );
    let module = optimization.create_module_with_function(func);
    let mut analysis = EscapeAnalysis::new();

    analysis.analyze_module(&module).expect("escape analysis should succeed");

    assert!(analysis.can_stack_allocate(&module.functions[0].name, ValueId(71)));
    assert_eq!(analysis.get_escape_state(&module.functions[0].name, ValueId(2)), None);

    // ValueId(0) is stored but never used - should not escape
    assert_eq!(
        analysis.get_escape_state(&module.functions[0].name, ValueId(0)),
        Some(EscapeState::NoEscape),
        "dead-stored object should not escape"
    );
    assert!(
        analysis.can_stack_allocate(&module.functions[0].name, ValueId(0)),
        "dead-stored object should be stack-allocatable"
    );
}

#[rstest::rstest]
fn test_no_escape_local(optimization: OptimizationFixture) {
    // Create: object allocated and used only locally
    let instrs = vec![
        // Allocate object (ValueId 0)
        MirInstr::value(ValueId(0), MirOp::AllocObject { type_id: 0, size: 16 }),
        // Store to local (doesn't cause escape)
        MirInstr::effect(MirOp::Store { local: LocalId(0), value: ValueId(0) }),
        // Load from local (ValueId 1)
        MirInstr::value(ValueId(1), MirOp::Load {
            local: LocalId(0),
            ty: MirType::Object { type_id: Some(0) },
        }),
    ];
    let func = optimization.create_function_with_instrs_and_terminator(
        "test_no_escape",
        instrs,
        Terminator::Return(None),
    );
    let module = optimization.create_module_with_function(func);
    let mut analysis = EscapeAnalysis::new();

    analysis.analyze_module(&module).expect("escape analysis should succeed");

    // ValueId(0) is the allocated object - should not escape
    assert_eq!(
        analysis.get_escape_state(&module.functions[0].name, ValueId(0)),
        Some(EscapeState::NoEscape),
        "locally-used object should not escape"
    );
    assert!(
        analysis.can_stack_allocate(&module.functions[0].name, ValueId(0)),
        "locally-used object should be stack-allocatable"
    );
}
