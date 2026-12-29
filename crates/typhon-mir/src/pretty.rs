//! Pretty Printing for MIR
//!
//! This module provides human-readable formatting for MIR structures,
//! making it easier to debug and understand generated IR.

use std::fmt;

use crate::block::BasicBlock;
use crate::function::MirFunction;
use crate::instr::{BinOpKind, LocalId, MirConst, MirInstr, Terminator, UnOpKind, ValueId};
use crate::module::MirModule;

impl fmt::Display for MirModule {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "module {}", self.name)?;
        writeln!(formatter)?;

        writeln!(
            formatter,
            "{}",
            self.functions.iter().map(ToString::to_string).collect::<Vec<_>>().join("\n")
        )
    }
}

impl fmt::Display for MirFunction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            formatter,
            "func @{}({}) -> {} {{",
            self.name,
            self.params
                .iter()
                .map(|param| format!("%{}: {}", param.name, param.ty))
                .collect::<Vec<_>>()
                .join(", "),
            self.return_type
        )?;

        write!(formatter, "{}", self.blocks.iter().map(ToString::to_string).collect::<String>())?;

        writeln!(formatter, "}}")
    }
}

impl fmt::Display for BasicBlock {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "  bb{}:", self.id.0)?;

        write!(
            formatter,
            "{}",
            self.instrs
                .iter()
                .enumerate()
                .map(|(idx, instr)| format!("    %{idx} = {instr}"))
                .collect::<Vec<_>>()
                .join("\n")
        )?;

        if !self.instrs.is_empty() {
            writeln!(formatter)?;
        }

        writeln!(formatter, "    {}", self.terminator)
    }
}

impl fmt::Display for MirInstr {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AllocObject { type_id, size } => {
                write!(formatter, "alloc_object type={type_id}, size={size}")
            }
            Self::BinOp { op, lhs, rhs, ty } => {
                write!(formatter, "binop {op:?}, {lhs}, {rhs} : {ty}")
            }
            Self::Call { callee, args, ty } => {
                write!(
                    formatter,
                    "call {callee}({}): {ty}",
                    args.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
                )
            }
            Self::Cast { value, target_ty } => {
                write!(formatter, "cast {value} to {target_ty}")
            }
            Self::Const(c) => write!(formatter, "const {c}"),
            Self::CreateClosure { function_name, captures, ty } => {
                write!(
                    formatter,
                    "create_closure @{function_name}, [{}] : {ty}",
                    captures.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
                )
            }
            Self::DecRef(val) => write!(formatter, "decref {val}"),
            Self::GetAttr { object, attr, ty } => {
                write!(formatter, "getattr {object}.{attr} : {ty}")
            }
            Self::GetCapture { closure, index, ty } => {
                write!(formatter, "get_capture {closure}, {index} : {ty}")
            }
            Self::GetClassAttr { type_id, attr, ty } => {
                write!(formatter, "get_class_attr type={type_id}, {attr} : {ty}")
            }
            Self::GetItem { object, key, ty } => {
                write!(formatter, "getitem {object}[{key}] : {ty}")
            }
            Self::IncRef(val) => write!(formatter, "incref {val}"),
            Self::InstanceOf { object, type_id } => {
                write!(formatter, "instanceof {object}, type={type_id}")
            }
            Self::Load { local, ty } => write!(formatter, "load {local} : {ty}"),
            Self::LoadGlobal { name, ty } => write!(formatter, "load_global @{name} : {ty}"),
            Self::MethodCall { object, method, args, ty } => {
                write!(
                    formatter,
                    "method_call {object}.{method}({}) : {ty}",
                    args.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
                )
            }
            Self::Phi { incoming, ty } => {
                write!(
                    formatter,
                    "phi [{}] : {ty}",
                    incoming
                        .iter()
                        .map(|(block, val)| format!("bb{}: {val}", block.0))
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            }
            Self::SetAttr { object, attr, value } => {
                write!(formatter, "setattr {object}.{attr} = {value}")
            }
            Self::SetCapture { closure, index, value } => {
                write!(formatter, "set_capture {closure}, {index} = {value}")
            }
            Self::SetItem { object, key, value } => {
                write!(formatter, "setitem {object}[{key}] = {value}")
            }
            Self::Store { local, value } => write!(formatter, "store {local}, {value}"),
            Self::StoreGlobal { name, value } => write!(formatter, "store_global @{name}, {value}"),
            Self::UnOp { op, operand, ty } => {
                write!(formatter, "unop {op:?}, {operand} : {ty}")
            }
        }
    }
}

impl fmt::Display for Terminator {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Branch(target) => write!(formatter, "br bb{}", target.0),
            Self::CondBranch { condition, then_block, else_block } => {
                write!(formatter, "cond_br {condition}, bb{}, bb{}", then_block.0, else_block.0)
            }
            Self::Invoke { callee, args, normal, unwind, ty } => {
                write!(
                    formatter,
                    "invoke {callee}({}) normal bb{}, unwind bb{} : {ty}",
                    args.iter().map(ToString::to_string).collect::<Vec<_>>().join(", "),
                    normal.0,
                    unwind.0
                )
            }
            Self::Raise(val) => write!(formatter, "raise {val}"),
            Self::Return(Some(val)) => write!(formatter, "ret {val}"),
            Self::Return(None) => write!(formatter, "ret"),
            Self::Unreachable => write!(formatter, "unreachable"),
        }
    }
}

impl fmt::Display for MirConst {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool(b) => write!(formatter, "{b} : Bool"),
            Self::Float(fl) => write!(formatter, "{fl} : Float"),
            Self::Int(i) => write!(formatter, "{i} : Int"),
            Self::None => write!(formatter, "none : None"),
            Self::Str(s) => write!(formatter, "\"{s}\" : Str"),
        }
    }
}

impl fmt::Display for ValueId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "%{}", self.0)
    }
}

impl fmt::Display for LocalId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "%{}", self.0)
    }
}

impl fmt::Display for BinOpKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Add => write!(formatter, "Add"),
            Self::And => write!(formatter, "And"),
            Self::BitAnd => write!(formatter, "BitAnd"),
            Self::BitOr => write!(formatter, "BitOr"),
            Self::BitXor => write!(formatter, "BitXor"),
            Self::Div => write!(formatter, "Div"),
            Self::Eq => write!(formatter, "Eq"),
            Self::FloorDiv => write!(formatter, "FloorDiv"),
            Self::Ge => write!(formatter, "Ge"),
            Self::Gt => write!(formatter, "Gt"),
            Self::Le => write!(formatter, "Le"),
            Self::Lt => write!(formatter, "Lt"),
            Self::Mod => write!(formatter, "Mod"),
            Self::Mul => write!(formatter, "Mul"),
            Self::Ne => write!(formatter, "Ne"),
            Self::Or => write!(formatter, "Or"),
            Self::Pow => write!(formatter, "Pow"),
            Self::Shl => write!(formatter, "Shl"),
            Self::Shr => write!(formatter, "Shr"),
            Self::Sub => write!(formatter, "Sub"),
        }
    }
}

impl fmt::Display for UnOpKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BitNot => write!(formatter, "BitNot"),
            Self::Neg => write!(formatter, "Neg"),
            Self::Not => write!(formatter, "Not"),
        }
    }
}
