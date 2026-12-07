//! Assignment statement parsing (assignment, augmented assignment, annotated assignment).

use typhon_ast::nodes::{
    AnyNode,
    AssignmentStmt,
    AugmentedAssignmentOp,
    AugmentedAssignmentStmt,
    NodeID,
    NodeKind,
};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::context::{Context, ContextType};
use crate::parser::{Parse, Parser};

impl Parse for AssignmentStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;

        if parser.is_annotated_assignment() {
            let target = parser.parse_expression()?;
            parser.expect(TokenKind::Colon)?;

            parser.context_stack.push(Context::new(
                ContextType::TypeAnnotation,
                None,
                parser.context_stack.current_indent_level(),
            ));

            let type_annotation = parser.parse_expression()?;
            drop(parser.context_stack.pop());

            parser.expect(TokenKind::Assign)?;
            let value = parser.parse_expression()?;
            let end_pos = parser.get_node_span(value)?.end;
            let span = Span::new(start_pos, end_pos);
            let assignment = Self::new(target, value, NodeID::placeholder(), span);
            let node_id = parser.ast.alloc_node(
                NodeKind::Statement,
                AnyNode::AssignmentStmt(assignment),
                span,
            );

            parser.set_parent(target, node_id);
            parser.set_parent(type_annotation, node_id);
            parser.set_parent(value, node_id);
            parser.expect_statement_end()?;

            return Ok(node_id);
        }

        let mut target = parser.parse_expression()?;

        if parser.check(TokenKind::Comma) {
            let mut targets = vec![target];

            while parser.check(TokenKind::Comma) {
                parser.skip();

                if parser.check(TokenKind::Assign) {
                    break;
                }

                let next_target = parser.parse_expression()?;
                targets.push(next_target);
            }

            target = parser.create_tuple_literal(targets);
        }

        parser.expect(TokenKind::Assign)?;

        let mut value = parser.parse_expression()?;

        if parser.check(TokenKind::Comma) {
            let mut elements = vec![value];

            while parser.check(TokenKind::Comma) {
                parser.skip();

                if parser.matches(&[TokenKind::Newline, TokenKind::Semicolon, TokenKind::EndOfFile])
                {
                    break;
                }

                let element = parser.parse_expression()?;
                elements.push(element);
            }

            value = parser.create_tuple_literal(elements);
        }

        let end_pos = parser.get_node_span(value)?.end;
        let span = Span::new(start_pos, end_pos);
        let assignment = Self::new(target, value, NodeID::placeholder(), span);

        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::AssignmentStmt(assignment), span);

        parser.set_parent(target, node_id);
        parser.set_parent(value, node_id);
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}

impl Parse for AugmentedAssignmentStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        let target = parser.parse_expression()?;
        let op_token = parser.current_token().clone();

        let op = match op_token.kind {
            TokenKind::PlusEqual => AugmentedAssignmentOp::Add,
            TokenKind::MinusEqual => AugmentedAssignmentOp::Sub,
            TokenKind::StarEqual => AugmentedAssignmentOp::Mul,
            TokenKind::SlashEqual => AugmentedAssignmentOp::Div,
            TokenKind::DoubleSlashEqual => AugmentedAssignmentOp::FloorDiv,
            TokenKind::PercentEqual => AugmentedAssignmentOp::Mod,
            TokenKind::DoubleStarEqual => AugmentedAssignmentOp::Pow,
            TokenKind::LeftShiftEqual => AugmentedAssignmentOp::LShift,
            TokenKind::RightShiftEqual => AugmentedAssignmentOp::RShift,
            TokenKind::AmpersandEqual => AugmentedAssignmentOp::BitAnd,
            TokenKind::PipeEqual => AugmentedAssignmentOp::BitOr,
            TokenKind::CaretEqual => AugmentedAssignmentOp::BitXor,
            TokenKind::AtEqual => AugmentedAssignmentOp::MatMul,
            _ => {
                let span = parser.create_source_span(op_token.span.start, op_token.span.end);
                return Err(ParseError::unexpected_token(
                    op_token.kind,
                    vec![TokenKind::PlusEqual, TokenKind::MinusEqual],
                    span,
                ));
            }
        };

        parser.skip();

        let value = parser.parse_expression()?;
        let end_pos = parser.get_node_span(value)?.end;
        let span = Span::new(start_pos, end_pos);
        let stmt = Self::new(target, op, value, NodeID::placeholder(), span);

        let node_id = parser.ast.alloc_node(
            NodeKind::Statement,
            AnyNode::AugmentedAssignmentStmt(stmt),
            span,
        );

        parser.set_parent(target, node_id);
        parser.set_parent(value, node_id);
        parser.expect_statement_end()?;

        Ok(node_id)
    }
}
