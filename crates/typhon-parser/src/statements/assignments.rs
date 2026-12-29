//! Assignment statement parsing (assignment, augmented assignment, annotated assignment).

use typhon_ast::node::{AnyNode, NodeID, NodeKind};
use typhon_ast::statements::{AssignmentStmt, AugmentedAssignmentOp, AugmentedAssignmentStmt};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::context::{Context, ContextType};
use crate::diagnostics::{ParseError, ParseResult};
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
            let assignment = Self::new(target, value);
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
            target = parser.parse_assignment_targets(target)?;
        }

        parser.expect(TokenKind::Assign)?;

        let mut value = parser.parse_expression()?;

        if parser.check(TokenKind::Comma) {
            value = parser.parse_assignment_values(value)?;
        }

        let end_pos = parser.get_node_span(value)?.end;
        let span = Span::new(start_pos, end_pos);
        let assignment = Self::new(target, value);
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
        let stmt = Self::new(target, op, value);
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

impl Parser<'_> {
    /// Parse comma-separated assignment targets after the first expression.
    fn parse_assignment_targets(&mut self, first: NodeID) -> ParseResult<NodeID> {
        let mut targets = vec![first];

        while self.check(TokenKind::Comma) {
            self.skip();

            if self.check(TokenKind::Assign) {
                break;
            }

            let next_target = self.parse_expression()?;

            targets.push(next_target);
        }

        Ok(self.create_tuple_literal(targets))
    }

    /// Parse comma-separated assignment values after the first expression.
    fn parse_assignment_values(&mut self, first: NodeID) -> ParseResult<NodeID> {
        let mut elements = vec![first];

        while self.check(TokenKind::Comma) {
            self.skip();

            if self.matches(&[TokenKind::Newline, TokenKind::Semicolon, TokenKind::EndOfFile]) {
                break;
            }

            let element = self.parse_expression()?;

            elements.push(element);
        }

        Ok(self.create_tuple_literal(elements))
    }
}
