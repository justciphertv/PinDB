// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! Pratt parser for expressions, with the precedence table from `docs/SQL_GRAMMAR.md`.
//!
//! Binding levels, lowest first: `OR` 1, `AND` 2, prefix `NOT` 3, comparisons and postfix
//! `IS [NOT] NULL` 4 (non-associative), `||` 5, `+ -` 6, `* / %` 7, prefix `+ -` 8.
//!
//! The parser keeps its own stack of suspended frames on the heap instead of recursing. A frame is
//! one level of nesting: a parenthesized expression, a prefix operator's operand, or the right side
//! of a binary operator. Pushing a frame is the only place nesting grows, and it is checked against
//! `Limits::max_expression_depth`. So deep input gives a controlled error, and the Rust stack use
//! stays constant however deep the input is. Debug builds would otherwise need several kilobytes of
//! stack per level.
//!
//! Every node also reports its tree height: one more than the taller of its children. The height
//! must stay within the same limit. That bounds the depth of the finished tree, so the recursive
//! `Drop`, `Debug` and binder passes over it cannot overflow the stack on long left-associative
//! chains either.

use super::{ParamStyle, Parser, syntax_at, unsupported_at};
use crate::ast::{BinaryOp, Expr, ExprKind, Ident, Literal, UnaryOp};
use crate::lexer::{Keyword, Token, TokenKind, blob_value, string_value};
use crate::{Error, ErrorKind, Result, Span};

const LEVEL_OR: u8 = 1;
const LEVEL_AND: u8 = 2;
const LEVEL_NOT: u8 = 3;
const LEVEL_COMPARE: u8 = 4;
const LEVEL_CONCAT: u8 = 5;
const LEVEL_ADD: u8 = 6;
const LEVEL_MUL: u8 = 7;
const LEVEL_UNARY: u8 = 8;

/// A binary operator or the postfix `IS [NOT] NULL`.
#[derive(Clone, Copy)]
enum Infix {
    Binary(BinaryOp),
    IsNull,
}

/// What a suspended expression does with its value once the value is complete.
enum Wrap {
    /// The whole expression. Completing it finishes the parse.
    Top,
    /// A parenthesized expression. The closing `)` comes next. The span is the `(`.
    Paren(Span),
    /// The operand of a prefix operator. The span is the operator.
    Unary(UnaryOp, Span),
    /// One argument of a function call. The arguments before it are in `args`; a `,` opens the
    /// next one and `)` ends the call.
    Call {
        name: Ident,
        args: Vec<Expr>,
        /// The tallest argument so far.
        height: usize,
        distinct: bool,
    },
    /// The right side of a binary operator, combined with the saved left side.
    Binary {
        op: BinaryOp,
        level: u8,
        left: Expr,
        left_height: usize,
    },
}

/// One suspended level of the expression parser: a loop over infix operators that binds at
/// `min` and at least as tightly.
struct Frame {
    min: u8,
    /// The operand parsed so far, with its tree height.
    left: Option<(Expr, usize)>,
    /// True when the last operator applied in this loop was a comparison. A second comparison at
    /// the same level would chain, which is a syntax error.
    compared: bool,
    wrap: Wrap,
}

impl Frame {
    fn new(min: u8, wrap: Wrap) -> Self {
        Self {
            min,
            left: None,
            compared: false,
            wrap,
        }
    }
}

impl Parser<'_> {
    /// A full expression, parsed from the lowest level.
    pub(super) fn expr(&mut self) -> Result<Expr> {
        Ok(self.expr_tree()?.0)
    }

    /// The expression loop. The current frame is always the innermost open level. Descending into a
    /// nested level pushes the current frame and makes the new one current. Completing a level pops
    /// the parent and gives it the finished value as its operand.
    fn expr_tree(&mut self) -> Result<(Expr, usize)> {
        let mut stack: Vec<Frame> = Vec::new();
        let mut cur = Frame::new(0, Wrap::Top);
        loop {
            if cur.left.is_none() {
                self.start_operand(&mut stack, &mut cur)?;
                continue;
            }
            // An operand is complete. Apply infix operators while they bind at least as tightly
            // as this level's `min`.
            let action = match self.infix() {
                Some((infix, level)) if level >= cur.min => Some((infix, level)),
                Some(_) => None,
                None => {
                    self.reject_negated_predicate()?;
                    None
                }
            };
            let Some((infix, level)) = action else {
                if let Some(value) = self.complete(&mut stack, &mut cur)? {
                    return Ok(value);
                }
                continue;
            };
            if level == LEVEL_COMPARE && cur.compared {
                return Err(self.chained_comparison());
            }
            match infix {
                Infix::IsNull => {
                    let (operand, height) = take_left(&mut cur)?;
                    cur.left = Some(self.is_null(operand, height)?);
                    cur.compared = true;
                }
                Infix::Binary(op) => {
                    self.advance();
                    // The loop, not recursion, handles the next operator of a chain. Only the
                    // right side opens a new level, and that level binds tighter than this one.
                    let (left, left_height) = take_left(&mut cur)?;
                    let child = Frame::new(
                        level + 1,
                        Wrap::Binary {
                            op,
                            level,
                            left,
                            left_height,
                        },
                    );
                    self.descend(&mut stack, &mut cur, child)?;
                }
            }
        }
    }

    /// Handles the start of an operand when the current frame has none yet. A prefix operator or
    /// `(` opens a new level. Anything else is a primary, which completes the operand directly.
    fn start_operand(&mut self, stack: &mut Vec<Frame>, cur: &mut Frame) -> Result<()> {
        let token = self.next_token_or_expression()?;
        match token.kind {
            TokenKind::Keyword(Keyword::Not) => {
                self.open_unary(stack, cur, token, UnaryOp::Not, LEVEL_NOT)
            }
            TokenKind::Minus => self.open_unary(stack, cur, token, UnaryOp::Neg, LEVEL_UNARY),
            TokenKind::Plus => self.open_unary(stack, cur, token, UnaryOp::Plus, LEVEL_UNARY),
            TokenKind::LParen => {
                self.advance();
                if self.is_kw(Keyword::Select) {
                    return Err(unsupported_at(self.current_span(), "a subquery"));
                }
                let child = Frame::new(0, Wrap::Paren(token.span));
                self.descend(stack, cur, child)
            }
            TokenKind::Identifier | TokenKind::QuotedIdentifier
                if self.peek_nth_kind(1) == Some(TokenKind::LParen) =>
            {
                self.open_call(stack, cur)
            }
            _ => {
                cur.left = Some(self.primary()?);
                Ok(())
            }
        }
    }

    /// `name(` starts a function call. `name(*)` and `name()` complete at once; otherwise each
    /// argument is parsed in its own frame, so arguments nest under the depth limit like any
    /// other expression.
    fn open_call(&mut self, stack: &mut Vec<Frame>, cur: &mut Frame) -> Result<()> {
        let name = self.ident()?;
        self.expect(TokenKind::LParen, "`(`")?;
        if self.peek_kind() == Some(TokenKind::Star) {
            self.advance();
            let close = self.expect(TokenKind::RParen, "`)`")?;
            let span = name.span.to(close);
            let node = ExprKind::Function {
                name,
                args: Vec::new(),
                star: true,
                distinct: false,
            };
            cur.left = Some((Expr::new(node, span), 1));
            return Ok(());
        }
        let distinct = self.eat_kw(Keyword::Distinct);
        if !distinct && self.peek_kind() == Some(TokenKind::RParen) {
            let close = self.advance();
            let span = name.span.to(close);
            let node = ExprKind::Function {
                name,
                args: Vec::new(),
                star: false,
                distinct: false,
            };
            cur.left = Some((Expr::new(node, span), 1));
            return Ok(());
        }
        let child = Frame::new(
            0,
            Wrap::Call {
                name,
                args: Vec::new(),
                height: 0,
                distinct,
            },
        );
        self.descend(stack, cur, child)
    }

    /// Opens the operand of a prefix operator. The operand binds at the operator's own level, so
    /// `NOT a = b` is `NOT (a = b)` and `-a * b` is `(-a) * b`.
    fn open_unary(
        &mut self,
        stack: &mut Vec<Frame>,
        cur: &mut Frame,
        token: Token,
        op: UnaryOp,
        level: u8,
    ) -> Result<()> {
        self.advance();
        let child = Frame::new(level, Wrap::Unary(op, token.span));
        self.descend(stack, cur, child)
    }

    /// Makes `child` the current frame and suspends `cur` on the stack. This is the only place
    /// nesting grows, so the depth limit is checked here.
    fn descend(&mut self, stack: &mut Vec<Frame>, cur: &mut Frame, child: Frame) -> Result<()> {
        let max = self.limits.max_expression_depth;
        if stack.len() >= max {
            return Err(depth_error(self.current_span(), max));
        }
        let parent = std::mem::replace(cur, child);
        stack.push(parent);
        Ok(())
    }

    /// Completes the current frame, whose operand is ready and whose infix loop has ended. For a
    /// nested frame this builds the wrapping node, pops the parent, and gives it the node as its
    /// operand. Returns the finished expression when the outermost frame completes.
    fn complete(
        &mut self,
        stack: &mut Vec<Frame>,
        cur: &mut Frame,
    ) -> Result<Option<(Expr, usize)>> {
        let (value, value_height) = take_left(cur)?;
        let wrap = std::mem::replace(&mut cur.wrap, Wrap::Top);
        let (node, height, compared) = match wrap {
            Wrap::Top => return Ok(Some((value, value_height))),
            Wrap::Paren(open) => {
                let (node, height) = self.close_paren(open, value, value_height)?;
                (node, height, false)
            }
            Wrap::Call {
                name,
                mut args,
                height,
                distinct,
            } => {
                let height = height.max(value_height);
                if args.len() >= self.limits.max_list_items {
                    return Err(Error::at(
                        ErrorKind::LimitExceeded,
                        value.span,
                        "too many function arguments",
                    ));
                }
                args.push(value);
                if self.eat(TokenKind::Comma) {
                    // The next argument gets a fresh frame at the same depth.
                    *cur = Frame::new(
                        0,
                        Wrap::Call {
                            name,
                            args,
                            height,
                            distinct,
                        },
                    );
                    return Ok(None);
                }
                let close = self.expect(TokenKind::RParen, "`,` or `)`")?;
                let span = name.span.to(close);
                let height = height + 1;
                self.check_height(height, span)?;
                let node = ExprKind::Function {
                    name,
                    args,
                    star: false,
                    distinct,
                };
                (Expr::new(node, span), height, false)
            }
            Wrap::Unary(op, start) => {
                let (node, height) = make_unary(
                    op,
                    start,
                    value,
                    value_height,
                    self.limits.max_expression_depth,
                )?;
                (node, height, false)
            }
            Wrap::Binary {
                op,
                level,
                left,
                left_height,
            } => {
                let (node, height) = make_binary(
                    op,
                    left,
                    left_height,
                    value,
                    value_height,
                    self.limits.max_expression_depth,
                )?;
                (node, height, level == LEVEL_COMPARE)
            }
        };
        let Some(parent) = stack.pop() else {
            return Err(Error::new(
                ErrorKind::Syntax,
                "internal parser error: unbalanced expression frames",
            ));
        };
        *cur = parent;
        cur.left = Some((node, height));
        cur.compared = compared;
        Ok(None)
    }

    /// The closing `)` of a parenthesized expression, and the node for it.
    fn close_paren(
        &mut self,
        open: Span,
        inner: Expr,
        inner_height: usize,
    ) -> Result<(Expr, usize)> {
        let close = self.expect(TokenKind::RParen, "`)`")?;
        let span = open.to(close);
        let height = inner_height + 1;
        self.check_height(height, span)?;
        Ok((Expr::new(ExprKind::Nested(Box::new(inner)), span), height))
    }

    /// Postfix `IS [NOT] NULL`. The cursor is on `IS`.
    fn is_null(&mut self, operand: Expr, height: usize) -> Result<(Expr, usize)> {
        self.advance();
        let negated = self.eat_kw(Keyword::Not);
        let end = self.expect_kw(Keyword::Null)?;
        let span = operand.span.to(end);
        let height = height + 1;
        self.check_height(height, span)?;
        let node = ExprKind::IsNull {
            operand: Box::new(operand),
            negated,
        };
        Ok((Expr::new(node, span), height))
    }

    /// A primary: a literal, parameter or column reference. It has no nesting, so it is parsed
    /// without the frame stack.
    fn primary(&mut self) -> Result<(Expr, usize)> {
        let token = self.next_token_or_expression()?;
        match token.kind {
            TokenKind::Parameter(number) => {
                self.advance();
                Ok((self.parameter(token, number)?, 1))
            }
            TokenKind::Identifier | TokenKind::QuotedIdentifier => Ok((self.column_ref()?, 1)),
            TokenKind::Integer(_)
            | TokenKind::Decimal
            | TokenKind::String
            | TokenKind::Blob
            | TokenKind::Keyword(Keyword::True | Keyword::False | Keyword::Null) => {
                Ok((self.literal()?, 1))
            }
            _ => Err(self.primary_error(token)),
        }
    }

    fn next_token_or_expression(&self) -> Result<Token> {
        match self.peek() {
            Some(token) => Ok(token),
            None => Err(self.unexpected("an expression")),
        }
    }

    /// The infix operator at the cursor, with its binding level.
    fn infix(&self) -> Option<(Infix, u8)> {
        let kind = self.peek_kind()?;
        Some(match kind {
            TokenKind::Keyword(Keyword::Or) => (Infix::Binary(BinaryOp::Or), LEVEL_OR),
            TokenKind::Keyword(Keyword::And) => (Infix::Binary(BinaryOp::And), LEVEL_AND),
            TokenKind::Eq => (Infix::Binary(BinaryOp::Eq), LEVEL_COMPARE),
            TokenKind::NotEq => (Infix::Binary(BinaryOp::NotEq), LEVEL_COMPARE),
            TokenKind::Lt => (Infix::Binary(BinaryOp::Lt), LEVEL_COMPARE),
            TokenKind::LtEq => (Infix::Binary(BinaryOp::LtEq), LEVEL_COMPARE),
            TokenKind::Gt => (Infix::Binary(BinaryOp::Gt), LEVEL_COMPARE),
            TokenKind::GtEq => (Infix::Binary(BinaryOp::GtEq), LEVEL_COMPARE),
            TokenKind::Keyword(Keyword::Is) => (Infix::IsNull, LEVEL_COMPARE),
            TokenKind::Concat => (Infix::Binary(BinaryOp::Concat), LEVEL_CONCAT),
            TokenKind::Plus => (Infix::Binary(BinaryOp::Add), LEVEL_ADD),
            TokenKind::Minus => (Infix::Binary(BinaryOp::Sub), LEVEL_ADD),
            TokenKind::Star => (Infix::Binary(BinaryOp::Mul), LEVEL_MUL),
            TokenKind::Slash => (Infix::Binary(BinaryOp::Div), LEVEL_MUL),
            TokenKind::Percent => (Infix::Binary(BinaryOp::Rem), LEVEL_MUL),
            _ => return None,
        })
    }

    /// `NOT IN`, `NOT BETWEEN` and `NOT LIKE` after an operand are unsupported. Reports them
    /// instead of a generic error about the `NOT`.
    fn reject_negated_predicate(&self) -> Result<()> {
        if self.is_kw(Keyword::Not)
            && let Some(TokenKind::Keyword(next @ (Keyword::In | Keyword::Between | Keyword::Like))) =
                self.peek_nth_kind(1)
        {
            return Err(unsupported_at(
                self.current_span(),
                format!("NOT {}", next.as_str()),
            ));
        }
        Ok(())
    }

    /// A column reference: `column` or `table.column`. A name followed by `(` is a function call,
    /// which `start_operand` handles before this is reached.
    fn column_ref(&mut self) -> Result<Expr> {
        let first = self.ident()?;
        if self.eat(TokenKind::Dot) {
            let column = self.ident()?;
            let span = first.span.to(column.span);
            return Ok(Expr::new(
                ExprKind::Column {
                    table: Some(first),
                    column,
                },
                span,
            ));
        }
        let span = first.span;
        Ok(Expr::new(
            ExprKind::Column {
                table: None,
                column: first,
            },
            span,
        ))
    }

    /// A parameter token. `?` takes the next position. `$N` takes index `N - 1`. Mixing the two
    /// styles in one statement is an error.
    fn parameter(&mut self, token: Token, number: Option<u32>) -> Result<Expr> {
        let style = if number.is_some() {
            ParamStyle::Numbered
        } else {
            ParamStyle::Positional
        };
        if self.params.style.is_some_and(|used| used != style) {
            return Err(syntax_at(
                token.span,
                "cannot mix `?` and `$N` parameters in one statement",
            ));
        }
        self.params.style = Some(style);
        let index = match number {
            None => self.next_positional(token.span)?,
            Some(n) => self.numbered(token, n)?,
        };
        Ok(Expr::new(ExprKind::Parameter(index), token.span))
    }

    /// The index of the next `?` placeholder.
    fn next_positional(&mut self, span: Span) -> Result<u32> {
        let max = self.limits.max_parameters;
        let index = self.params.positional;
        if index >= max {
            return Err(parameter_limit(span, max));
        }
        self.params.positional += 1;
        u32::try_from(index).map_err(|_| parameter_limit(span, max))
    }

    /// The zero-based index for `$N`, recording `N` for the parameter count.
    fn numbered(&mut self, token: Token, n: u32) -> Result<u32> {
        let max = self.limits.max_parameters;
        if (n as usize) > max {
            return Err(parameter_limit(token.span, max));
        }
        self.params.numbered = self.params.numbered.max(n);
        n.checked_sub(1).ok_or_else(|| {
            Error::at(
                ErrorKind::MalformedLiteral,
                token.span,
                "parameter numbers start at $1",
            )
        })
    }

    /// A literal token, as an expression.
    pub(super) fn literal(&mut self) -> Result<Expr> {
        let token = self.peek().ok_or_else(|| self.unexpected("a literal"))?;
        let literal = match token.kind {
            TokenKind::Integer(value) => Literal::Integer(value),
            TokenKind::Decimal => Literal::Decimal(self.text(token).to_owned()),
            TokenKind::String => Literal::String(string_value(self.source, &token).into_owned()),
            TokenKind::Blob => Literal::Blob(blob_value(self.source, &token)),
            TokenKind::Keyword(Keyword::True) => Literal::Boolean(true),
            TokenKind::Keyword(Keyword::False) => Literal::Boolean(false),
            TokenKind::Keyword(Keyword::Null) => Literal::Null,
            _ => return Err(self.unexpected("a literal")),
        };
        self.advance();
        Ok(Expr::new(ExprKind::Literal(literal), token.span))
    }

    /// A literal with an optional sign, as accepted by `DEFAULT`. Only constants are allowed.
    pub(super) fn literal_expr(&mut self) -> Result<Expr> {
        let op = match self.peek_kind() {
            Some(TokenKind::Plus) => UnaryOp::Plus,
            Some(TokenKind::Minus) => UnaryOp::Neg,
            _ => return self.literal(),
        };
        let start = self.advance();
        let operand = self.literal()?;
        let span = start.to(operand.span);
        self.check_height(2, span)?;
        Ok(Expr::new(
            ExprKind::Unary {
                op,
                operand: Box::new(operand),
            },
            span,
        ))
    }

    /// Fails if a node of tree height `height` would exceed the depth limit.
    fn check_height(&self, height: usize, span: Span) -> Result<()> {
        let max = self.limits.max_expression_depth;
        if height > max {
            Err(depth_error(span, max))
        } else {
            Ok(())
        }
    }

    /// The source text of a token.
    fn text(&self, token: Token) -> &str {
        token.span.slice(self.source).unwrap_or("")
    }

    /// The error for a token that cannot start an expression.
    fn primary_error(&self, token: Token) -> Error {
        match token.kind {
            TokenKind::Keyword(Keyword::Exists) => unsupported_at(token.span, "EXISTS"),
            _ => self.unexpected("an expression"),
        }
    }

    /// The error for `a < b < c` and similar chains.
    #[cold]
    #[inline(never)]
    fn chained_comparison(&self) -> Error {
        syntax_at(
            self.current_span(),
            "comparisons cannot be chained; add parentheses to make the order explicit",
        )
    }
}

/// Takes the operand of a frame. A frame reaches completion only with an operand, so a missing one
/// is an internal error, reported rather than panicking.
fn take_left(frame: &mut Frame) -> Result<(Expr, usize)> {
    frame.left.take().ok_or_else(|| {
        Error::new(
            ErrorKind::Syntax,
            "internal parser error: expression has no operand",
        )
    })
}

fn make_unary(
    op: UnaryOp,
    start: Span,
    operand: Expr,
    operand_height: usize,
    max: usize,
) -> Result<(Expr, usize)> {
    let span = start.to(operand.span);
    let height = operand_height + 1;
    if height > max {
        return Err(depth_error(span, max));
    }
    let node = ExprKind::Unary {
        op,
        operand: Box::new(operand),
    };
    Ok((Expr::new(node, span), height))
}

fn make_binary(
    op: BinaryOp,
    left: Expr,
    left_height: usize,
    right: Expr,
    right_height: usize,
    max: usize,
) -> Result<(Expr, usize)> {
    let span = left.span.to(right.span);
    let height = left_height.max(right_height) + 1;
    if height > max {
        return Err(depth_error(span, max));
    }
    let node = ExprKind::Binary {
        op,
        left: Box::new(left),
        right: Box::new(right),
    };
    Ok((Expr::new(node, span), height))
}

/// The error for expression nesting beyond `max`. Kept out of line so the expression loop stays
/// small.
#[cold]
#[inline(never)]
fn depth_error(span: Span, max: usize) -> Error {
    Error::at(
        ErrorKind::LimitExceeded,
        span,
        format!("expression nesting exceeds the depth limit of {max}"),
    )
}

/// The error for more parameters than `max_parameters` allows.
#[cold]
#[inline(never)]
fn parameter_limit(span: Span, max: usize) -> Error {
    Error::at(
        ErrorKind::LimitExceeded,
        span,
        format!("more than {max} parameters in one statement"),
    )
}
