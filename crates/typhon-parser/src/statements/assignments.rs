//! Assignment statement parsing (assignment, augmented assignment, annotated assignment).

use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::statements::{
    AnnotatedAssignmentStmt,
    AssignmentStmt,
    AugmentedAssignmentOp,
    AugmentedAssignmentStmt,
};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::context::{Context, ContextType};
use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};

impl Parse for AnnotatedAssignmentStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start = parser.current_token().span.start;
        let target = parser.parse_expression()?;

        parser.finish_annotated_assignment(start, target)
    }
}

impl Parse for AssignmentStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start_pos = parser.current_token().span.start;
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
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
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
    pub(super) fn finish_annotated_assignment(
        &mut self,
        start: usize,
        target: NodeId,
    ) -> ParseResult<NodeId> {
        let inner = self.ast.ungrouped(target);
        let node =
            self.ast.get_node(inner).ok_or_else(|| self.error("Expected an annotation target"))?;

        match &node.data {
            AnyNode::AttributeExpr(_) | AnyNode::SubscriptionExpr(_) => {}
            AnyNode::VariableExpr(_) if inner != target => {}
            _ => {
                let end = self.source[..self.current_token().span.start].trim_end().len();

                return Err(ParseError::invalid_syntax(
                    "Expected a single writable target for this annotation",
                    self.create_source_span(start, end),
                ));
            }
        }

        let (annotation, value) = self.parse_annotation_and_value()?;
        let span = Span::new(start, self.get_node_span(value.unwrap_or(annotation))?.end);

        self.expect_statement_end()?;

        let statement = AnnotatedAssignmentStmt::new(target, annotation, value);
        let id = self.ast.alloc_node(
            NodeKind::Statement,
            AnyNode::AnnotatedAssignmentStmt(statement),
            span,
        );

        self.set_parent(target, id);
        self.set_parent(annotation, id);

        if let Some(value) = value {
            self.set_parent(value, id);
        }

        Ok(id)
    }

    pub(super) fn parse_annotation_and_value(&mut self) -> ParseResult<(NodeId, Option<NodeId>)> {
        self.expect(TokenKind::Colon)?;
        self.context_stack.push(Context::new(
            ContextType::TypeAnnotation,
            None,
            self.context_stack.current_indent_level(),
        ));

        let annotation = self.parse_expression();

        drop(self.context_stack.pop());

        let annotation = annotation?;
        let value = if self.check(TokenKind::Assign) {
            self.skip();

            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok((annotation, value))
    }

    /// Parse comma-separated assignment targets after the first expression.
    fn parse_assignment_targets(&mut self, first: NodeId) -> ParseResult<NodeId> {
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
    fn parse_assignment_values(&mut self, first: NodeId) -> ParseResult<NodeId> {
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
