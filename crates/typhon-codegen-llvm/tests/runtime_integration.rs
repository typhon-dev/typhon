//! Runtime integration tests for LLVM code generation.
//!
//! Tests runtime function calls for object operations, type operations,
//! and collection building.

#[path = "fixtures/context.rs"]
pub mod fixtures;

use fixtures::{TestContext, context};
use inkwell::context::Context;
use inkwell::values::BasicValue;
use typhon_codegen_llvm::context::CodegenContext;
use typhon_codegen_llvm::instructions;
use typhon_mir::instr::{MirConst, MirInstr, ValueId};
use typhon_mir::types::{MirType, TypeId};

trait RuntimeCalls {
    fn assert_getattr_translates(&mut self, object: ValueId, attr_name: &str);

    fn assert_instanceof_translates(&mut self, object: ValueId, type_id: TypeId);

    fn register_null_object(&mut self, value_id: ValueId);

    fn with_current_function(self) -> Self;
}

impl RuntimeCalls for CodegenContext<'_> {
    fn assert_getattr_translates(&mut self, object: ValueId, attr_name: &str) {
        let instr = MirInstr::GetAttr {
            object,
            attr: attr_name.to_string(),
            ty: MirType::Object { type_id: None },
        };
        let result = instructions::translate_instruction(self, &instr);

        assert!(
            result.is_ok(),
            "GetAttr with attribute '{attr_name}' should translate successfully"
        );
    }

    fn assert_instanceof_translates(&mut self, object: ValueId, type_id: TypeId) {
        let instr = MirInstr::InstanceOf { object, type_id };
        let result = instructions::translate_instruction(self, &instr);

        assert!(result.is_ok(), "InstanceOf with type_id {type_id} should translate successfully");
    }

    /// Maps a MIR value ID to an LLVM null pointer in the default address space.
    /// The tests translate instructions without executing the generated runtime calls.
    fn register_null_object(&mut self, value_id: ValueId) {
        let ptr_type = self.context.ptr_type(inkwell::AddressSpace::default());
        let null_ptr = ptr_type.const_null();

        self.set_value(value_id, null_ptr.as_basic_value_enum());
    }

    /// Runtime calls need the function containing the builder's insertion point as the active
    /// function.
    fn with_current_function(mut self) -> Self {
        let entry = self.builder.get_insert_block().expect("Missing entry block");

        self.current_function = Some(entry.get_parent().expect("Missing test function"));

        self
    }
}

#[rstest::rstest]
#[case::getattr("typhon_getattr")]
#[case::setattr("typhon_setattr")]
#[case::hasattr("typhon_hasattr")]
#[case::delattr("typhon_delattr")]
fn test_all_attribute_functions_declared(#[by_ref] context: &Context, #[case] name: &str) {
    let ctx = context.for_instructions().with_current_function();

    assert!(ctx.get_runtime_function(name).is_ok(), "{name} should be declared");
}

#[rstest::rstest]
#[case::list_new("typhon_list_new")]
#[case::list_append("typhon_list_append")]
#[case::dict_new("typhon_dict_new")]
#[case::dict_set("typhon_dict_set")]
#[case::tuple_new("typhon_tuple_new")]
#[case::tuple_set("typhon_tuple_set")]
fn test_all_collection_functions_declared(#[by_ref] context: &Context, #[case] name: &str) {
    let ctx = context.for_instructions().with_current_function();

    assert!(ctx.get_runtime_function(name).is_ok(), "{name} should be declared");
}

#[rstest::rstest]
#[case::getitem("typhon_getitem")]
#[case::setitem("typhon_setitem")]
#[case::delitem("typhon_delitem")]
fn test_all_item_functions_declared(#[by_ref] context: &Context, #[case] name: &str) {
    let ctx = context.for_instructions().with_current_function();

    assert!(ctx.get_runtime_function(name).is_ok(), "{name} should be declared");
}

#[rstest::rstest]
#[case::iter("typhon_iter")]
#[case::iter_next("typhon_iter_next")]
#[case::iter_has_next("typhon_iter_has_next")]
fn test_all_iteration_functions_declared(#[by_ref] context: &Context, #[case] name: &str) {
    let ctx = context.for_instructions().with_current_function();

    assert!(ctx.get_runtime_function(name).is_ok(), "{name} should be declared");
}

#[rstest::rstest]
#[case::str_concat("typhon_str_concat")]
#[case::str_format("typhon_str_format")]
fn test_all_string_functions_declared(#[by_ref] context: &Context, #[case] name: &str) {
    let ctx = context.for_instructions().with_current_function();

    assert!(ctx.get_runtime_function(name).is_ok(), "{name} should be declared");
}

#[rstest::rstest]
#[case::isinstance("typhon_isinstance")]
#[case::type_of("typhon_type_of")]
#[case::cast("typhon_cast")]
fn test_all_type_functions_declared(#[by_ref] context: &Context, #[case] name: &str) {
    let ctx = context.for_instructions().with_current_function();

    assert!(ctx.get_runtime_function(name).is_ok(), "{name} should be declared");
}

#[rstest::rstest]
fn test_cast_generates_runtime_call(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions().with_current_function();

    // Use a null pointer as the object operand.
    let obj_id = ValueId(1);

    ctx.register_null_object(obj_id);

    // Create Cast instruction
    let instr = MirInstr::Cast { value: obj_id, target_ty: MirType::Int };

    // Translate instruction
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok(), "Cast instruction should translate successfully");
    assert!(result.unwrap().is_some(), "Cast should return a value");

    // Verify LLVM IR contains call to typhon_cast
    let module_str = ctx.module.print_to_string().to_string();

    assert!(module_str.contains("typhon_cast"), "Generated IR should contain call to typhon_cast");
}

#[rstest::rstest]
fn test_getattr_generates_runtime_call(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions().with_current_function();

    // Read the attribute from a null object pointer.
    let obj_id = ValueId(1);

    ctx.register_null_object(obj_id);

    // Create GetAttr instruction
    let instr = MirInstr::GetAttr {
        object: obj_id,
        attr: "test_attr".to_string(),
        ty: MirType::Object { type_id: None },
    };

    // Translate instruction
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(
        result.is_ok(),
        "GetAttr instruction should translate successfully: {:?}",
        result.as_ref().err()
    );
    assert!(result.unwrap().is_some(), "GetAttr should return a value");

    // Verify LLVM IR contains call to typhon_getattr
    let module_str = ctx.module.print_to_string().to_string();

    assert!(
        module_str.contains("typhon_getattr"),
        "Generated IR should contain call to typhon_getattr"
    );
}

#[rstest::rstest]
#[case::attribute_foo(&["foo"])]
#[case::attribute_bar(&["bar"])]
#[case::attribute_baz(&["baz"])]
#[case::same_object(&["foo", "bar", "baz"])]
fn test_getattr_with_different_attribute_names(
    #[by_ref] context: &Context,
    #[case] attr_names: &[&str],
) {
    let mut ctx = context.for_instructions().with_current_function();
    let obj_id = ValueId(1);

    ctx.register_null_object(obj_id);

    for &attr_name in attr_names {
        ctx.assert_getattr_translates(obj_id, attr_name);
    }
}

#[rstest::rstest]
fn test_getattr_with_missing_object(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions().with_current_function();

    // Create GetAttr instruction with non-existent object
    let obj_id = ValueId(999); // Not created

    let instr = MirInstr::GetAttr {
        object: obj_id,
        attr: "test_attr".to_string(),
        ty: MirType::Object { type_id: None },
    };

    // Should fail because object value doesn't exist
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_err(), "GetAttr with missing object should fail");
}

#[rstest::rstest]
fn test_getitem_generates_runtime_call(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions().with_current_function();

    // Register null pointers for both the object and the key.
    let obj_id = ValueId(1);
    let key_id = ValueId(2);

    ctx.register_null_object(obj_id);
    ctx.register_null_object(key_id);

    // Create GetItem instruction
    let instr =
        MirInstr::GetItem { object: obj_id, key: key_id, ty: MirType::Object { type_id: None } };

    // Translate instruction
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok(), "GetItem instruction should translate successfully");
    assert!(result.unwrap().is_some(), "GetItem should return a value");

    // Verify LLVM IR contains call to typhon_getitem
    let module_str = ctx.module.print_to_string().to_string();

    assert!(
        module_str.contains("typhon_getitem"),
        "Generated IR should contain call to typhon_getitem"
    );
}

#[rstest::rstest]
fn test_getitem_with_integer_key(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions().with_current_function();
    let obj_id = ValueId(1);

    ctx.register_null_object(obj_id);

    // Create integer constant as key
    let key_instr = MirInstr::Const(MirConst::Int(42));
    let key_val = instructions::translate_instruction(&mut ctx, &key_instr).unwrap().unwrap();
    let key_id = ValueId(2);

    ctx.set_value(key_id, key_val);

    // Create GetItem instruction
    let instr =
        MirInstr::GetItem { object: obj_id, key: key_id, ty: MirType::Object { type_id: None } };
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok(), "GetItem with integer key should translate successfully");
}

#[rstest::rstest]
fn test_instanceof_generates_runtime_call(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions().with_current_function();

    // Use a null pointer as the object operand.
    let obj_id = ValueId(1);

    ctx.register_null_object(obj_id);

    // Create InstanceOf instruction
    let type_id: TypeId = 123;
    let instr = MirInstr::InstanceOf { object: obj_id, type_id };

    // Translate instruction
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok(), "InstanceOf instruction should translate successfully");
    assert!(result.unwrap().is_some(), "InstanceOf should return a value");

    // Verify LLVM IR contains call to typhon_isinstance
    let module_str = ctx.module.print_to_string().to_string();

    assert!(
        module_str.contains("typhon_isinstance"),
        "Generated IR should contain call to typhon_isinstance"
    );
}

#[rstest::rstest]
#[case::type_1(&[1])]
#[case::type_42(&[42])]
#[case::type_100(&[100])]
#[case::type_999(&[999])]
#[case::same_object(&[1, 42, 100, 999])]
fn test_instanceof_with_different_type_ids(
    #[by_ref] context: &Context,
    #[case] type_ids: &[TypeId],
) {
    let mut ctx = context.for_instructions().with_current_function();
    let obj_id = ValueId(1);

    ctx.register_null_object(obj_id);

    for &type_id in type_ids {
        ctx.assert_instanceof_translates(obj_id, type_id);
    }
}

#[rstest::rstest]
fn test_setattr_generates_runtime_call(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions().with_current_function();

    // Register null pointers for both the object and the assigned value.
    let obj_id = ValueId(1);
    let val_id = ValueId(2);

    ctx.register_null_object(obj_id);
    ctx.register_null_object(val_id);

    // Create SetAttr instruction
    let instr = MirInstr::SetAttr { object: obj_id, attr: "test_attr".to_string(), value: val_id };

    // Translate instruction
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok(), "SetAttr instruction should translate successfully");
    assert!(result.unwrap().is_none(), "SetAttr should not return a value");

    // Verify LLVM IR contains call to typhon_setattr
    let module_str = ctx.module.print_to_string().to_string();

    assert!(
        module_str.contains("typhon_setattr"),
        "Generated IR should contain call to typhon_setattr"
    );
}

#[rstest::rstest]
fn test_setitem_generates_runtime_call(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions().with_current_function();

    // Register null pointers for the object, key and value.
    let obj_id = ValueId(1);
    let key_id = ValueId(2);
    let val_id = ValueId(3);

    ctx.register_null_object(obj_id);
    ctx.register_null_object(key_id);
    ctx.register_null_object(val_id);

    // Create SetItem instruction
    let instr = MirInstr::SetItem { object: obj_id, key: key_id, value: val_id };

    // Translate instruction
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_ok(), "SetItem instruction should translate successfully");
    assert!(result.unwrap().is_none(), "SetItem should not return a value");

    // Verify LLVM IR contains call to typhon_setitem
    let module_str = ctx.module.print_to_string().to_string();

    assert!(
        module_str.contains("typhon_setitem"),
        "Generated IR should contain call to typhon_setitem"
    );
}

#[rstest::rstest]
fn test_setitem_with_missing_value(#[by_ref] context: &Context) {
    let mut ctx = context.for_instructions().with_current_function();

    // Register null pointers for the object and key, but leave the value ID unbound.
    let obj_id = ValueId(1);
    let key_id = ValueId(2);
    let val_id = ValueId(999); // Not created

    ctx.register_null_object(obj_id);
    ctx.register_null_object(key_id);

    let instr = MirInstr::SetItem { object: obj_id, key: key_id, value: val_id };

    // Should fail because value doesn't exist
    let result = instructions::translate_instruction(&mut ctx, &instr);

    assert!(result.is_err(), "SetItem with missing value should fail");
}
