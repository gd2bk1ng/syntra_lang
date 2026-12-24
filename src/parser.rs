use crate::ast::*;
use crate::nesting::excessive_nesting_span;
use crate::tokens::{Span, Token, TokenKind};

#[derive(Debug, Clone, Copy)]
pub struct TokenCursor<'tokens, 'src> {
    tokens: &'tokens [Token<'src>],
    position: usize,
}

impl<'tokens, 'src> TokenCursor<'tokens, 'src> {
    pub fn new(tokens: &'tokens [Token<'src>]) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }
    pub fn position(&self) -> usize {
        self.position
    }
    pub fn current(&self) -> Option<&'tokens Token<'src>> {
        self.tokens.get(self.position)
    }
    pub fn peek(&self, distance: usize) -> Option<&'tokens Token<'src>> {
        self.tokens.get(self.position.saturating_add(distance))
    }
    pub fn bump(&mut self) -> Option<&'tokens Token<'src>> {
        let t = self.current();
        if t.is_some() {
            self.position += 1;
        }
        t
    }
    pub fn is_eof(&self) -> bool {
        self.current()
            .map(|t| matches!(t.kind, TokenKind::Eof))
            .unwrap_or(true)
    }
    pub fn remaining(&self) -> &'tokens [Token<'src>] {
        self.tokens.get(self.position..).unwrap_or(&[])
    }
    pub fn previous(&self) -> Option<&'tokens Token<'src>> {
        self.position
            .checked_sub(1)
            .and_then(|i| self.tokens.get(i))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ParseError<'a> {
    UnexpectedEof {
        expected: &'static str,
        span: Span,
    },
    UnexpectedToken {
        expected: &'static str,
        found: TokenKind<'a>,
        span: Span,
    },
    /// The source exceeds the shared recursive syntax nesting limit.
    NestingLimitExceeded {
        span: Span,
        limit: usize,
    },
}

impl<'a> ParseError<'a> {
    fn unexpected(expected: &'static str, token: &Token<'a>) -> Self {
        Self::UnexpectedToken {
            expected,
            found: token.kind,
            span: token.span,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct ParseReport<'a> {
    pub program: Program<'a>,
    pub errors: Vec<ParseError<'a>>,
}

impl<'a> ParseReport<'a> {
    pub fn is_success(&self) -> bool {
        self.errors.is_empty()
    }
}

pub struct Parser<'tokens, 'src> {
    cursor: TokenCursor<'tokens, 'src>,
    nesting_depth: usize,
}

impl<'tokens, 'src> Parser<'tokens, 'src> {
    pub fn new(tokens: &'tokens [Token<'src>]) -> Self {
        Self {
            cursor: TokenCursor::new(tokens),
            nesting_depth: 0,
        }
    }
    pub fn cursor(&self) -> TokenCursor<'tokens, 'src> {
        self.cursor
    }

    pub fn parse_program(&mut self) -> Result<Program<'src>, ParseError<'src>> {
        let start = self.current_span().map(|s| s.start).unwrap_or(0);
        let start_position = self
            .current_span()
            .map(|s| (s.line, s.column))
            .unwrap_or((1, 1));
        let mut declarations = Vec::new();
        while !self.cursor.is_eof() {
            declarations.push(self.parse_declaration()?);
        }
        let end = self.current_span().map(|s| s.end).unwrap_or(start);
        let program = Program {
            declarations,
            span: Span::with_pos(start, end, start_position.0, start_position.1),
        };
        if let Some(span) = excessive_nesting_span(&program) {
            return Err(ParseError::NestingLimitExceeded {
                span,
                limit: MAX_AST_NESTING_DEPTH,
            });
        }
        Ok(program)
    }

    /// Parse as much of the program as possible, recovering at stable syntax
    /// boundaries instead of aborting after the first malformed declaration.
    ///
    /// Recovery abandons a malformed declaration at its enclosing block
    /// boundary, preventing a block's closing brace from being reinterpreted
    /// as a top-level declaration. The fail-fast `parse_program` API is unchanged.
    pub fn parse_program_recovering(&mut self) -> ParseReport<'src> {
        let start = self.current_span().map(|s| s.start).unwrap_or(0);
        let start_position = self
            .current_span()
            .map(|s| (s.line, s.column))
            .unwrap_or((1, 1));
        let mut declarations = Vec::new();
        let mut errors = Vec::new();

        while !self.cursor.is_eof() {
            let declaration_start = self.cursor.position();
            match self.parse_declaration() {
                Ok(declaration) => declarations.push(declaration),
                Err(error) => {
                    errors.push(error);
                    self.synchronize(declaration_start);
                }
            }
        }

        let end = self.current_span().map(|s| s.end).unwrap_or(start);
        let program = Program {
            declarations,
            span: Span::with_pos(start, end, start_position.0, start_position.1),
        };
        if let Some(span) = excessive_nesting_span(&program) {
            errors.push(ParseError::NestingLimitExceeded {
                span,
                limit: MAX_AST_NESTING_DEPTH,
            });
        }
        ParseReport { program, errors }
    }

    fn with_nesting<T>(
        &mut self,
        parse: impl FnOnce(&mut Self) -> Result<T, ParseError<'src>>,
    ) -> Result<T, ParseError<'src>> {
        let span = self.current_span().unwrap_or(Span::new(0, 0));
        if self.nesting_depth >= MAX_AST_NESTING_DEPTH {
            return Err(ParseError::NestingLimitExceeded {
                span,
                limit: MAX_AST_NESTING_DEPTH,
            });
        }
        self.nesting_depth += 1;
        let result = parse(self);
        self.nesting_depth -= 1;
        result
    }

    fn synchronize(&mut self, declaration_start: usize) {
        // Reconstruct the brace depth consumed by the failed declaration. If
        // parsing failed inside a block, discard the rest of that declaration
        // through its matching closing brace instead of stopping at an inner
        // statement semicolon and leaking the block's '}' to top-level parsing.
        let mut block_depth = self
            .cursor
            .tokens
            .get(declaration_start..self.cursor.position())
            .unwrap_or_default()
            .iter()
            .fold(0usize, |depth, token| match token.kind {
                TokenKind::LBrace => depth + 1,
                TokenKind::RBrace => depth.saturating_sub(1),
                _ => depth,
            });

        if block_depth > 0 {
            while let Some(token) = self.current() {
                match token.kind {
                    TokenKind::LBrace => {
                        block_depth += 1;
                        self.bump();
                    }
                    TokenKind::RBrace => {
                        block_depth -= 1;
                        self.bump();
                        if block_depth == 0 {
                            break;
                        }
                    }
                    TokenKind::Eof => break,
                    _ => {
                        self.bump();
                    }
                }
            }
            return;
        }

        // Errors before entering a block still recover at a declaration-level
        // separator. Always consume at least one token when possible.
        while let Some(token) = self.current() {
            match token.kind {
                TokenKind::Semicolon | TokenKind::RBrace => {
                    self.bump();
                    break;
                }
                TokenKind::Eof => break,
                _ => {
                    self.bump();
                }
            }
        }
    }

    fn parse_declaration(&mut self) -> Result<Declaration<'src>, ParseError<'src>> {
        if self.at_word("fn") {
            return Ok(Declaration::Function(self.parse_function(false)?));
        }
        if self.at(TokenKind::At) && self.peek_word(1, "grad") {
            self.bump();
            self.expect_word("grad")?;
            return Ok(Declaration::Function(self.parse_function(true)?));
        }
        if self.at_word("intent") {
            return Ok(Declaration::Intent(self.parse_intent()?));
        }
        if self.at_word("rule") {
            return Ok(Declaration::Rule(self.parse_rule()?));
        }
        let t = self.current().ok_or(ParseError::UnexpectedEof {
            expected: "declaration",
            span: Span::new(0, 0),
        })?;
        Err(ParseError::unexpected("fn, intent, rule, or @grad", t))
    }

    fn parse_function(&mut self, grad: bool) -> Result<Function<'src>, ParseError<'src>> {
        let start_token = self.expect_word("fn")?;
        let start = start_token.span.start;
        let name = self.expect_identifier()?;
        self.expect(TokenKind::LParen, "(")?;
        let params = self.parse_params()?;
        self.expect(TokenKind::RParen, ")")?;
        let return_type = if self.at(TokenKind::Arrow) {
            self.bump();
            Some(self.parse_type()?)
        } else {
            None
        };
        let body = self.parse_block()?;
        let body_end = body.span.end;
        Ok(Function {
            name,
            params,
            return_type,
            body,
            span: Span::with_pos(
                start,
                body_end,
                start_token.span.line,
                start_token.span.column,
            ),
            grad,
        })
    }

    fn parse_rule(&mut self) -> Result<Rule<'src>, ParseError<'src>> {
        let start_token = self.expect_word("rule")?;
        let start = start_token.span.start;
        let name = self.expect_identifier()?;
        self.expect(TokenKind::LParen, "(")?;
        let params = self.parse_params()?;
        self.expect(TokenKind::RParen, ")")?;
        let return_type = if self.at(TokenKind::Arrow) {
            self.bump();
            Some(self.parse_type()?)
        } else {
            None
        };
        let body = self.parse_block()?;
        let body_end = body.span.end;
        Ok(Rule {
            name,
            params,
            return_type,
            body,
            span: Span::with_pos(
                start,
                body_end,
                start_token.span.line,
                start_token.span.column,
            ),
        })
    }

    fn parse_intent(&mut self) -> Result<Intent<'src>, ParseError<'src>> {
        let start_token = self.expect_word("intent")?;
        let start = start_token.span.start;
        let name = self.expect_identifier()?;
        self.expect(TokenKind::LBrace, "{")?;

        let mut members = Vec::new();
        while !self.at(TokenKind::RBrace) {
            if self.cursor.is_eof() {
                return Err(ParseError::UnexpectedEof {
                    expected: "}",
                    span: Span::with_pos(
                        start,
                        start,
                        start_token.span.line,
                        start_token.span.column,
                    ),
                });
            }

            let member_start = self.current_span().unwrap_or(start_token.span);
            let member_name = match self.current() {
                Some(token) => match token.kind {
                    TokenKind::Identifier(name) => name,
                    _ => return Err(ParseError::unexpected("intent member", token)),
                },
                None => {
                    return Err(ParseError::UnexpectedEof {
                        expected: "intent member",
                        span: member_start,
                    });
                }
            };

            let value = match member_name {
                "goal" => IntentValue::Goal(self.parse_goal()?),
                "effects" => IntentValue::Effects(self.parse_effects()?),
                "uncertainty" => IntentValue::Uncertainty(self.parse_uncertainty()?),
                "governance" => IntentValue::Governance(self.parse_governance()?),
                _ => {
                    self.bump();
                    match self.current().map(|t| t.kind) {
                        Some(TokenKind::StringLiteral { raw }) => {
                            self.bump();
                            IntentValue::String(raw)
                        }
                        Some(TokenKind::LBrace) => IntentValue::Block(self.parse_block()?),
                        _ => {
                            let t = self.current().ok_or(ParseError::UnexpectedEof {
                                expected: "string literal or block",
                                span: member_start,
                            })?;
                            return Err(ParseError::unexpected("string literal or block", t));
                        }
                    }
                }
            };

            let end = match &value {
                IntentValue::String(_) => self.previous_end().unwrap_or(member_start.end),
                IntentValue::Block(block) => block.span.end,
                IntentValue::Goal(goal) => goal.span.end,
                IntentValue::Effects(effects) => effects.span.end,
                IntentValue::Uncertainty(uncertainty) => uncertainty.span.end,
                IntentValue::Governance(governance) => governance.span.end,
            };
            members.push(IntentMember {
                name: member_name,
                value,
                span: Span::with_pos(
                    member_start.start,
                    end,
                    member_start.line,
                    member_start.column,
                ),
            });
        }

        let close = self.expect(TokenKind::RBrace, "}")?;
        Ok(Intent {
            name,
            members,
            span: Span::with_pos(
                start,
                close.span.end,
                start_token.span.line,
                start_token.span.column,
            ),
        })
    }

    fn parse_goal(&mut self) -> Result<Goal<'src>, ParseError<'src>> {
        let start_token = self.expect_word("goal")?;
        let start = start_token.span.start;
        let name = self.expect_identifier()?;
        self.expect(TokenKind::LBrace, "{")?;
        let mut members = Vec::new();

        while !self.at(TokenKind::RBrace) {
            if self.cursor.is_eof() {
                return Err(ParseError::UnexpectedEof {
                    expected: "}",
                    span: start_token.span,
                });
            }

            let member_token = self.current().ok_or(ParseError::UnexpectedEof {
                expected: "goal member",
                span: start_token.span,
            })?;
            let member_name = match member_token.kind {
                TokenKind::Identifier(name) => name,
                _ => return Err(ParseError::unexpected("goal member", member_token)),
            };
            let member_start = member_token.span;

            self.bump();
            let member = match member_name {
                "description" => {
                    let token = self.expect_string_literal()?;
                    GoalMember::Description {
                        value: match token.kind {
                            TokenKind::StringLiteral { raw } => raw,
                            _ => unreachable!(),
                        },
                        span: Span::with_pos(
                            member_start.start,
                            token.span.end,
                            member_start.line,
                            member_start.column,
                        ),
                    }
                }
                "priority" => {
                    let value = self.parse_expression()?;
                    let span = Span::with_pos(
                        member_start.start,
                        value.span().end,
                        member_start.line,
                        member_start.column,
                    );
                    GoalMember::Priority { value, span }
                }
                "condition" => {
                    let value = self.parse_expression()?;
                    let span = Span::with_pos(
                        member_start.start,
                        value.span().end,
                        member_start.line,
                        member_start.column,
                    );
                    GoalMember::Condition { value, span }
                }
                "target" => {
                    let value = self.parse_expression()?;
                    let span = Span::with_pos(
                        member_start.start,
                        value.span().end,
                        member_start.line,
                        member_start.column,
                    );
                    GoalMember::Target { value, span }
                }
                _ => {
                    return Err(ParseError::unexpected(
                        "description, priority, condition, or target",
                        member_token,
                    ));
                }
            };

            members.push(member);
            self.consume_optional_semicolon();
        }

        let close = self.expect(TokenKind::RBrace, "}")?;
        Ok(Goal {
            name,
            members,
            span: Span::with_pos(
                start,
                close.span.end,
                start_token.span.line,
                start_token.span.column,
            ),
        })
    }

    fn parse_effects(&mut self) -> Result<Effects<'src>, ParseError<'src>> {
        let start_token = self.expect_word("effects")?;
        let start = start_token.span.start;
        self.expect(TokenKind::LBrace, "{")?;
        let mut items = Vec::new();

        while !self.at(TokenKind::RBrace) {
            if self.cursor.is_eof() {
                return Err(ParseError::UnexpectedEof {
                    expected: "}",
                    span: start_token.span,
                });
            }

            let token = self.current().ok_or(ParseError::UnexpectedEof {
                expected: "effect item",
                span: start_token.span,
            })?;
            let name = match token.kind {
                TokenKind::Identifier(name) => name,
                _ => return Err(ParseError::unexpected("effect identifier", token)),
            };
            let span = token.span;
            self.bump();
            items.push(EffectItem { name, span });

            if self.at(TokenKind::Comma) {
                self.bump();
            } else if !self.at(TokenKind::RBrace) {
                let current = self.current().unwrap();
                return Err(ParseError::unexpected("',' or '}'", current));
            }
        }

        let close = self.expect(TokenKind::RBrace, "}")?;
        Ok(Effects {
            items,
            span: Span::with_pos(
                start,
                close.span.end,
                start_token.span.line,
                start_token.span.column,
            ),
        })
    }

    fn parse_uncertainty(&mut self) -> Result<Uncertainty<'src>, ParseError<'src>> {
        let start_token = self.expect_word("uncertainty")?;
        let start = start_token.span.start;
        self.expect(TokenKind::LBrace, "{")?;
        let mut members = Vec::new();

        while !self.at(TokenKind::RBrace) {
            if self.cursor.is_eof() {
                return Err(ParseError::UnexpectedEof {
                    expected: "}",
                    span: start_token.span,
                });
            }

            let member_token = self.current().ok_or(ParseError::UnexpectedEof {
                expected: "uncertainty member",
                span: start_token.span,
            })?;
            let member_name = match member_token.kind {
                TokenKind::Identifier(name) => name,
                _ => return Err(ParseError::unexpected("uncertainty member", member_token)),
            };
            let member_start = member_token.span;
            self.bump();

            let member = match member_name {
                "confidence" => {
                    let value = self.parse_expression()?;
                    UncertaintyMember::Confidence {
                        span: Span::with_pos(
                            member_start.start,
                            value.span().end,
                            member_start.line,
                            member_start.column,
                        ),
                        value,
                    }
                }
                "assumption" => {
                    let token = self.expect_string_literal()?;
                    UncertaintyMember::Assumption {
                        value: match token.kind {
                            TokenKind::StringLiteral { raw } => raw,
                            _ => unreachable!(),
                        },
                        span: Span::with_pos(
                            member_start.start,
                            token.span.end,
                            member_start.line,
                            member_start.column,
                        ),
                    }
                }
                "evidence" => {
                    let value = self.parse_expression()?;
                    UncertaintyMember::Evidence {
                        span: Span::with_pos(
                            member_start.start,
                            value.span().end,
                            member_start.line,
                            member_start.column,
                        ),
                        value,
                    }
                }
                "source" => {
                    let token = self.expect_string_literal()?;
                    UncertaintyMember::Source {
                        value: match token.kind {
                            TokenKind::StringLiteral { raw } => raw,
                            _ => unreachable!(),
                        },
                        span: Span::with_pos(
                            member_start.start,
                            token.span.end,
                            member_start.line,
                            member_start.column,
                        ),
                    }
                }
                "claim" => UncertaintyMember::Claim(self.parse_claim(member_start)?),
                _ => {
                    return Err(ParseError::unexpected(
                        "confidence, assumption, evidence, source, or claim",
                        member_token,
                    ));
                }
            };

            members.push(member);
            self.consume_optional_semicolon();
        }

        let close = self.expect(TokenKind::RBrace, "}")?;
        Ok(Uncertainty {
            members,
            span: Span::with_pos(
                start,
                close.span.end,
                start_token.span.line,
                start_token.span.column,
            ),
        })
    }

    fn parse_governance(&mut self) -> Result<Governance<'src>, ParseError<'src>> {
        let start_token = self.expect_word("governance")?;
        let start = start_token.span.start;
        self.expect(TokenKind::LBrace, "{")?;
        let mut members = Vec::new();

        while !self.at(TokenKind::RBrace) {
            if self.cursor.is_eof() {
                return Err(ParseError::UnexpectedEof {
                    expected: "}",
                    span: start_token.span,
                });
            }

            let member_token = self.current().ok_or(ParseError::UnexpectedEof {
                expected: "governance member",
                span: start_token.span,
            })?;
            let member_name = match member_token.kind {
                TokenKind::Identifier(name) => name,
                _ => return Err(ParseError::unexpected("governance member", member_token)),
            };
            let member_start = member_token.span;
            self.bump();

            let member = match member_name {
                "requires" => {
                    let token = self.expect_identifier_token()?;
                    GovernanceMember::Requires {
                        value: match token.kind {
                            TokenKind::Identifier(value) => value,
                            _ => unreachable!(),
                        },
                        span: Span::with_pos(
                            member_start.start,
                            token.span.end,
                            member_start.line,
                            member_start.column,
                        ),
                    }
                }
                "approval" => {
                    let token = self.expect_identifier_token()?;
                    GovernanceMember::Approval {
                        value: match token.kind {
                            TokenKind::Identifier(value) => value,
                            _ => unreachable!(),
                        },
                        span: Span::with_pos(
                            member_start.start,
                            token.span.end,
                            member_start.line,
                            member_start.column,
                        ),
                    }
                }
                "policy" => {
                    let token = self.expect_string_literal()?;
                    GovernanceMember::Policy {
                        value: match token.kind {
                            TokenKind::StringLiteral { raw } => raw,
                            _ => unreachable!(),
                        },
                        span: Span::with_pos(
                            member_start.start,
                            token.span.end,
                            member_start.line,
                            member_start.column,
                        ),
                    }
                }
                "constraint" => {
                    let value = self.parse_expression()?;
                    let value_end = value.span().end;
                    GovernanceMember::Constraint {
                        value,
                        span: Span::with_pos(
                            member_start.start,
                            value_end,
                            member_start.line,
                            member_start.column,
                        ),
                    }
                }
                _ => {
                    return Err(ParseError::unexpected(
                        "requires, approval, policy, or constraint",
                        member_token,
                    ));
                }
            };

            members.push(member);
            self.consume_optional_semicolon();
        }

        let close = self.expect(TokenKind::RBrace, "}")?;
        Ok(Governance {
            members,
            span: Span::with_pos(
                start,
                close.span.end,
                start_token.span.line,
                start_token.span.column,
            ),
        })
    }

    fn parse_claim(&mut self, keyword_span: Span) -> Result<Claim<'src>, ParseError<'src>> {
        let name_token = self.expect_identifier_token()?;
        let (name, name_span) = match name_token.kind {
            TokenKind::Identifier(name) => (name, name_token.span),
            _ => unreachable!(),
        };
        self.expect(TokenKind::Colon, ":")?;
        let declared_type = self.parse_type()?;
        self.expect(TokenKind::LBrace, "{")?;
        let mut members = Vec::new();

        while !self.at(TokenKind::RBrace) {
            if self.cursor.is_eof() {
                return Err(ParseError::UnexpectedEof {
                    expected: "}",
                    span: keyword_span,
                });
            }

            let member_token = self.current().ok_or(ParseError::UnexpectedEof {
                expected: "claim member",
                span: keyword_span,
            })?;
            let member_name = match member_token.kind {
                TokenKind::Identifier(name) => name,
                _ => return Err(ParseError::unexpected("claim member", member_token)),
            };
            let member_start = member_token.span;
            self.bump();

            let member = match member_name {
                "confidence" => {
                    let token = self.current().ok_or(ParseError::UnexpectedEof {
                        expected: "numeric literal",
                        span: member_start,
                    })?;
                    let value = match token.kind {
                        TokenKind::IntLiteral(value) => value as f64,
                        TokenKind::FloatLiteral(value) => value,
                        _ => return Err(ParseError::unexpected("numeric literal", token)),
                    };
                    let token_span = token.span;
                    self.bump();
                    ClaimMember::Confidence {
                        value,
                        span: Span::with_pos(
                            member_start.start,
                            token_span.end,
                            member_start.line,
                            member_start.column,
                        ),
                    }
                }
                "evidence" => {
                    let token = self.expect_identifier_token()?;
                    let name = match token.kind {
                        TokenKind::Identifier(name) => name,
                        _ => unreachable!(),
                    };
                    ClaimMember::Evidence {
                        name,
                        span: Span::with_pos(
                            member_start.start,
                            token.span.end,
                            member_start.line,
                            member_start.column,
                        ),
                    }
                }
                "source" => {
                    let token = self.expect_string_literal()?;
                    let value = match token.kind {
                        TokenKind::StringLiteral { raw } => raw,
                        _ => unreachable!(),
                    };
                    ClaimMember::Source {
                        value,
                        span: Span::with_pos(
                            member_start.start,
                            token.span.end,
                            member_start.line,
                            member_start.column,
                        ),
                    }
                }
                _ => {
                    return Err(ParseError::unexpected(
                        "confidence, evidence, or source",
                        member_token,
                    ));
                }
            };
            members.push(member);
            self.consume_optional_semicolon();
        }

        let close = self.expect(TokenKind::RBrace, "}")?;
        Ok(Claim {
            name,
            name_span,
            declared_type,
            members,
            span: Span::with_pos(
                keyword_span.start,
                close.span.end,
                keyword_span.line,
                keyword_span.column,
            ),
        })
    }

    fn expect_string_literal(&mut self) -> Result<Token<'src>, ParseError<'src>> {
        let token = self.current().ok_or(ParseError::UnexpectedEof {
            expected: "string literal",
            span: Span::new(0, 0),
        })?;
        match token.kind {
            TokenKind::StringLiteral { .. } => Ok(*self.bump().unwrap()),
            _ => Err(ParseError::unexpected("string literal", token)),
        }
    }

    fn expect_identifier_token(&mut self) -> Result<Token<'src>, ParseError<'src>> {
        let token = self.current().ok_or(ParseError::UnexpectedEof {
            expected: "identifier",
            span: Span::new(0, 0),
        })?;
        match token.kind {
            TokenKind::Identifier(_) => Ok(*self.bump().unwrap()),
            _ => Err(ParseError::unexpected("identifier", token)),
        }
    }

    fn consume_optional_semicolon(&mut self) {
        if self.at(TokenKind::Semicolon) {
            self.bump();
        }
    }

    fn parse_params(&mut self) -> Result<Vec<Parameter<'src>>, ParseError<'src>> {
        let mut params = Vec::new();
        if self.at(TokenKind::RParen) {
            return Ok(params);
        }
        loop {
            let name_span = self.current_span().unwrap_or(Span::new(0, 0));
            let name = self.expect_identifier()?;
            self.expect(TokenKind::Colon, ":")?;
            let ty = self.parse_type()?;
            let end = ty.span.end;
            params.push(Parameter {
                name,
                ty,
                span: span_from_origin(name_span, end),
            });
            if self.at(TokenKind::Comma) {
                self.bump();
                if self.at(TokenKind::RParen) {
                    break;
                }
            } else {
                break;
            }
        }
        Ok(params)
    }

    fn parse_type(&mut self) -> Result<TypeRef<'src>, ParseError<'src>> {
        self.with_nesting(|parser| parser.parse_type_inner(false))
    }

    fn parse_type_argument(&mut self) -> Result<TypeRef<'src>, ParseError<'src>> {
        self.with_nesting(|parser| parser.parse_type_inner(true))
    }

    fn parse_type_inner(
        &mut self,
        allow_numeric_name: bool,
    ) -> Result<TypeRef<'src>, ParseError<'src>> {
        let origin = self.current_span().unwrap_or(Span::new(0, 0));
        let start = origin.start;
        let name = match self.current() {
            Some(token) => match token.kind {
                TokenKind::Identifier(name) => {
                    self.bump();
                    name
                }
                TokenKind::IntLiteral(_) | TokenKind::FloatLiteral(_) if allow_numeric_name => {
                    let lexeme = token.lexeme;
                    self.bump();
                    lexeme
                }
                _ => return Err(ParseError::unexpected("type identifier", token)),
            },
            None => {
                return Err(ParseError::UnexpectedEof {
                    expected: "type",
                    span: Span::new(0, 0),
                });
            }
        };
        let mut arguments = Vec::new();
        if self.at(TokenKind::LessThan) {
            self.bump();
            loop {
                arguments.push(self.parse_type_argument()?);
                if self.at(TokenKind::Comma) {
                    self.bump();
                    continue;
                }
                break;
            }
            self.expect(TokenKind::GreaterThan, ">")?;
        }
        let end = self.previous_end().unwrap_or(start);
        Ok(TypeRef {
            name,
            arguments,
            span: span_from_origin(origin, end),
        })
    }

    fn parse_block(&mut self) -> Result<Block<'src>, ParseError<'src>> {
        self.with_nesting(|parser| parser.parse_block_inner())
    }

    fn parse_block_inner(&mut self) -> Result<Block<'src>, ParseError<'src>> {
        let open = self.expect(TokenKind::LBrace, "{")?;
        let mut statements = Vec::new();
        while !self.at(TokenKind::RBrace) {
            if self.cursor.is_eof() {
                return Err(ParseError::UnexpectedEof {
                    expected: "}",
                    span: open.span,
                });
            }
            statements.push(self.parse_statement()?);
        }
        let close = self.expect(TokenKind::RBrace, "}")?;
        Ok(Block {
            statements,
            span: Span::with_pos(
                open.span.start,
                close.span.end,
                open.span.line,
                open.span.column,
            ),
        })
    }

    fn parse_statement(&mut self) -> Result<Statement<'src>, ParseError<'src>> {
        if self.at_word("let") {
            let start_token = *self.expect_word("let")?;
            let name = self.expect_identifier()?;
            let value = if self.at(TokenKind::Equal) {
                self.bump();
                Some(self.parse_expression()?)
            } else {
                None
            };
            let semi = self.expect(TokenKind::Semicolon, ";")?;
            return Ok(Statement::Let {
                name,
                value,
                span: span_from_origin(start_token.span, semi.span.end),
            });
        }
        if self.at_word("return") {
            let start_token = *self.expect_word("return")?;
            let value = self.parse_expression()?;
            let semi = self.expect(TokenKind::Semicolon, ";")?;
            return Ok(Statement::Return {
                value,
                span: span_from_origin(start_token.span, semi.span.end),
            });
        }
        if self.at_word("backtrack") {
            let start_token = *self.expect_word("backtrack")?;
            let body = self.parse_block()?;
            return Ok(Statement::Backtrack {
                span: span_from_origin(start_token.span, body.span.end),
                body,
            });
        }
        let start_token_span = self.current_span().unwrap_or(Span::new(0, 0));
        let expression = self.parse_expression()?;
        let semi = self.expect(TokenKind::Semicolon, ";")?;
        Ok(Statement::Expression {
            expression,
            span: span_from_origin(start_token_span, semi.span.end),
        })
    }

    fn parse_expression(&mut self) -> Result<Expression<'src>, ParseError<'src>> {
        self.with_nesting(|parser| parser.parse_binary(0))
    }

    fn parse_binary(&mut self, min: u8) -> Result<Expression<'src>, ParseError<'src>> {
        let mut left = self.parse_unary()?;
        while let Some((op, precedence)) = self.binary_operator() {
            if precedence < min {
                break;
            }
            self.bump();
            let right = self.parse_binary(precedence + 1)?;
            let left_span = left.span();
            let right_span = right.span();
            let span = span_from_origin(left_span, right_span.end);
            left = Expression::Binary {
                left: Box::new(left),
                operator: op,
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expression<'src>, ParseError<'src>> {
        // Collect prefix operators iteratively. Deep unary chains must not
        // consume one Rust call frame per operator.
        let mut operators = Vec::new();
        loop {
            let operator = match self.current().map(|token| token.kind) {
                Some(TokenKind::Minus) => Some(UnaryOp::Negate),
                Some(TokenKind::Bang) => Some(UnaryOp::Not),
                _ => None,
            };
            let Some(operator) = operator else {
                break;
            };
            let span = self.current_span().unwrap_or(Span::new(0, 0));
            if self.nesting_depth.saturating_add(operators.len()) >= MAX_AST_NESTING_DEPTH {
                return Err(ParseError::NestingLimitExceeded {
                    span,
                    limit: MAX_AST_NESTING_DEPTH,
                });
            }
            self.bump();
            operators.push((operator, span));
        }

        let is_min_signed_literal = operators.len() == 1
            && operators[0].0 == UnaryOp::Negate
            && matches!(
                self.current().map(|token| token.kind),
                Some(TokenKind::IntLiteral(value)) if value == (i64::MAX as u64) + 1
            );

        self.nesting_depth += operators.len();
        let parsed = if is_min_signed_literal {
            let start_span = operators[0].1;
            let literal_span = self.current_span().unwrap_or(start_span);
            self.bump();
            self.parse_postfix_tail(Expression::Literal(
                Literal::Integer(i64::MIN),
                span_from_origin(start_span, literal_span.end),
            ))
        } else {
            self.parse_postfix()
        };
        self.nesting_depth -= operators.len();
        let mut expression = parsed?;

        let operators = if is_min_signed_literal {
            Vec::new()
        } else {
            operators
        };

        for (operator, start_span) in operators.into_iter().rev() {
            let span = span_from_origin(start_span, expression.span().end);
            expression = Expression::Unary {
                operator,
                operand: Box::new(expression),
                span,
            };
        }
        Ok(expression)
    }

    fn parse_postfix(&mut self) -> Result<Expression<'src>, ParseError<'src>> {
        let expression = self.parse_primary()?;
        self.parse_postfix_tail(expression)
    }

    fn parse_postfix_tail(
        &mut self,
        mut expression: Expression<'src>,
    ) -> Result<Expression<'src>, ParseError<'src>> {
        while self.at(TokenKind::LParen) {
            self.bump();
            let mut arguments = Vec::new();
            if !self.at(TokenKind::RParen) {
                loop {
                    arguments.push(self.parse_expression()?);
                    if self.at(TokenKind::Comma) {
                        self.bump();
                        continue;
                    }
                    break;
                }
            }
            let close = self.expect(TokenKind::RParen, ")")?;
            let span = span_from_origin(expression.span(), close.span.end);
            expression = Expression::Call {
                callee: Box::new(expression),
                arguments,
                span,
            };
        }
        Ok(expression)
    }

    fn parse_primary(&mut self) -> Result<Expression<'src>, ParseError<'src>> {
        let token = self.current().ok_or(ParseError::UnexpectedEof {
            expected: "expression",
            span: Span::new(0, 0),
        })?;
        match token.kind {
            TokenKind::Identifier(name)
                if name == "symbolic" && self.peek_kind(1) == Some(TokenKind::LParen) =>
            {
                let origin = token.span;
                self.bump();
                self.expect(TokenKind::LParen, "(")?;
                let id = self.expect_identifier()?;
                let close = self.expect(TokenKind::RParen, ")")?;
                Ok(Expression::Symbolic {
                    identifier: id,
                    span: span_from_origin(origin, close.span.end),
                })
            }
            TokenKind::Identifier(name)
                if name == "modify" && self.peek_kind(1) == Some(TokenKind::LParen) =>
            {
                let origin = token.span;
                self.bump();
                self.expect(TokenKind::LParen, "(")?;
                let target = self.expect_identifier()?;
                self.expect(TokenKind::Comma, ",")?;
                let patch = self.parse_expression()?;
                let close = self.expect(TokenKind::RParen, ")")?;
                Ok(Expression::SelfModify {
                    target,
                    patch: Box::new(patch),
                    span: span_from_origin(origin, close.span.end),
                })
            }
            TokenKind::Identifier(name) => {
                let span = token.span;
                self.bump();
                Ok(Expression::Identifier(name, span))
            }
            TokenKind::IntLiteral(v) => {
                let value = i64::try_from(v)
                    .map_err(|_| ParseError::unexpected("signed 64-bit integer", token))?;
                let span = token.span;
                self.bump();
                Ok(Expression::Literal(Literal::Integer(value), span))
            }
            TokenKind::FloatLiteral(v) => {
                let span = token.span;
                self.bump();
                Ok(Expression::Literal(Literal::Float(v), span))
            }
            TokenKind::StringLiteral { raw } => {
                let span = token.span;
                self.bump();
                Ok(Expression::Literal(Literal::String(raw), span))
            }
            TokenKind::BoolLiteral(v) => {
                let span = token.span;
                self.bump();
                Ok(Expression::Literal(Literal::Boolean(v), span))
            }
            TokenKind::LBrace => Ok(Expression::Block(self.parse_block()?)),
            _ => Err(ParseError::unexpected("expression", token)),
        }
    }

    fn binary_operator(&self) -> Option<(BinaryOp, u8)> {
        match self.current().map(|t| t.kind) {
            Some(TokenKind::OrOr) => Some((BinaryOp::Or, 1)),
            Some(TokenKind::AndAnd) => Some((BinaryOp::And, 2)),
            Some(TokenKind::EqualEqual) => Some((BinaryOp::Equal, 3)),
            Some(TokenKind::NotEqual) => Some((BinaryOp::NotEqual, 3)),
            Some(TokenKind::LessThan) => Some((BinaryOp::Less, 4)),
            Some(TokenKind::LessEqual) => Some((BinaryOp::LessEqual, 4)),
            Some(TokenKind::GreaterThan) => Some((BinaryOp::Greater, 4)),
            Some(TokenKind::GreaterEqual) => Some((BinaryOp::GreaterEqual, 4)),
            Some(TokenKind::Plus) => Some((BinaryOp::Add, 5)),
            Some(TokenKind::Minus) => Some((BinaryOp::Subtract, 5)),
            Some(TokenKind::Star) => Some((BinaryOp::Multiply, 6)),
            Some(TokenKind::Slash) => Some((BinaryOp::Divide, 6)),
            _ => None,
        }
    }

    fn expect_identifier(&mut self) -> Result<&'src str, ParseError<'src>> {
        let t = self.current().ok_or(ParseError::UnexpectedEof {
            expected: "identifier",
            span: Span::new(0, 0),
        })?;
        match t.kind {
            TokenKind::Identifier(name) => {
                self.bump();
                Ok(name)
            }
            _ => Err(ParseError::unexpected("identifier", t)),
        }
    }
    fn expect_word(
        &mut self,
        word: &'static str,
    ) -> Result<&'tokens Token<'src>, ParseError<'src>> {
        let t = self.current().ok_or(ParseError::UnexpectedEof {
            expected: word,
            span: Span::new(0, 0),
        })?;
        if matches!(t.kind, TokenKind::Identifier(v) if v == word) {
            return Ok(self.bump().unwrap());
        }
        Err(ParseError::unexpected(word, t))
    }
    fn expect(
        &mut self,
        kind: TokenKind<'src>,
        expected: &'static str,
    ) -> Result<&'tokens Token<'src>, ParseError<'src>> {
        let t = self.current().ok_or(ParseError::UnexpectedEof {
            expected,
            span: Span::new(0, 0),
        })?;
        if t.kind == kind {
            return Ok(self.bump().unwrap());
        }
        Err(ParseError::unexpected(expected, t))
    }
    fn at(&self, kind: TokenKind<'src>) -> bool {
        self.current().is_some_and(|t| t.kind == kind)
    }
    fn at_word(&self, word: &str) -> bool {
        self.current()
            .is_some_and(|t| matches!(t.kind, TokenKind::Identifier(v) if v == word))
    }
    fn peek_word(&self, n: usize, word: &str) -> bool {
        self.cursor
            .peek(n)
            .is_some_and(|t| matches!(t.kind, TokenKind::Identifier(v) if v == word))
    }
    fn peek_kind(&self, n: usize) -> Option<TokenKind<'src>> {
        self.cursor.peek(n).map(|t| t.kind)
    }
    fn current_span(&self) -> Option<Span> {
        self.current().map(|t| t.span)
    }
    fn previous_end(&self) -> Option<usize> {
        self.cursor.previous().map(|t| t.span.end)
    }
    fn bump(&mut self) -> Option<&'tokens Token<'src>> {
        self.cursor.bump()
    }

    fn current(&self) -> Option<&'tokens Token<'src>> {
        self.cursor.current()
    }
}

/// Build a composite expression span from its originating token/expression.
///
/// Token spans already carry the lexer's 1-based line and Unicode-character
/// column metadata. Reusing that origin preserves exact source coordinates
/// without making the parser retain or receive the source buffer.
fn span_from_origin(origin: Span, end: usize) -> Span {
    Span::with_pos(origin.start, end, origin.line, origin.column)
}

trait ExpressionSpan {
    fn span(&self) -> Span;
}
impl ExpressionSpan for Expression<'_> {
    fn span(&self) -> Span {
        match self {
            Expression::Identifier(_, s)
            | Expression::Literal(_, s)
            | Expression::Symbolic { span: s, .. }
            | Expression::SelfModify { span: s, .. }
            | Expression::Unary { span: s, .. }
            | Expression::Binary { span: s, .. }
            | Expression::Call { span: s, .. } => *s,
            Expression::Block(b) => b.span,
        }
    }
}
