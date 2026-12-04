use crate::parser::ParseError;
use crate::tokens::{Span, TokenKind};
use std::fmt;
use unicode_width::UnicodeWidthChar;

/// Diagnostic severity emitted by the SyntraLang parser infrastructure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Note,
}

/// A source-aware diagnostic whose location remains tied to the original input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic<'a> {
    pub severity: DiagnosticSeverity,
    pub code: &'static str,
    pub message: String,
    pub span: Span,
    pub source: &'a str,
}

impl<'a> Diagnostic<'a> {
    /// Return the original, unescaped source line. Prefer \`render\` for terminal output.
    pub fn source_line(&self) -> &'a str {
        let offset = safe_offset(self.source, self.span.start);
        let start = line_start(self.source, offset);
        let end = line_end(self.source, offset);
        &self.source[start..end]
    }

    pub fn byte_range(&self) -> std::ops::Range<usize> {
        self.span.start..self.span.end
    }

    pub fn render(&self) -> String {
        let safe_start = safe_offset(self.source, self.span.start);
        let line_start_offset = line_start(self.source, safe_start);
        let line_end_offset = line_end(self.source, safe_start);
        let line = &self.source[line_start_offset..line_end_offset];
        let rendered_line = render_source_segment(line, 0).0;
        let prefix_end = safe_start.saturating_sub(line_start_offset).min(line.len());
        let prefix = line.get(..prefix_end).unwrap_or("");
        let caret_column = render_source_segment(prefix, 0).1;

        let valid_range = self.span.start <= self.span.end
            && self.span.end <= self.source.len()
            && self.source.is_char_boundary(self.span.start)
            && self.source.is_char_boundary(self.span.end);
        let width = if valid_range {
            let highlight_end = self.span.end.min(line_end_offset).max(safe_start);
            let highlight = self.source.get(safe_start..highlight_end).unwrap_or("");
            let highlight_end_column = render_source_segment(highlight, caret_column).1;
            highlight_end_column.saturating_sub(caret_column).max(1)
        } else {
            1
        };

        let safe_message = render_source_segment(&self.message, 0).0;
        format!(
            "{}[{}]: {}\n --> {}:{} (bytes {}..{})\n  | {}\n  | {}{}",
            self.severity,
            self.code,
            safe_message,
            self.span.line,
            self.span.column,
            self.span.start,
            self.span.end,
            rendered_line,
            " ".repeat(caret_column),
            "^".repeat(width),
        )
    }
}

impl fmt::Display for DiagnosticSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Error => write!(f, "error"),
            Self::Warning => write!(f, "warning"),
            Self::Note => write!(f, "note"),
        }
    }
}

/// Converts parser errors into stable, source-aware diagnostics.
#[derive(Debug, Default, Clone, Copy)]
pub struct DiagnosticEngine;

impl DiagnosticEngine {
    pub fn parse_error<'a>(source: &'a str, error: ParseError<'a>) -> Diagnostic<'a> {
        let (code, message) = match &error {
            ParseError::UnexpectedEof { expected, .. } => (
                "SYN1001",
                format!("unexpected end of input; expected {expected}"),
            ),
            ParseError::UnexpectedToken {
                expected, found, ..
            } => (
                "SYN1002",
                format!("expected {expected}, found {}", token_kind_label(found)),
            ),
            ParseError::NestingLimitExceeded { limit, .. } => (
                "SYN1003",
                format!("maximum syntax nesting depth of {limit} was exceeded"),
            ),
        };

        let span = match error {
            ParseError::UnexpectedEof { span, .. }
            | ParseError::UnexpectedToken { span, .. }
            | ParseError::NestingLimitExceeded { span, .. } => span,
        };

        Diagnostic {
            severity: DiagnosticSeverity::Error,
            code,
            message,
            span,
            source,
        }
    }

    pub fn parse_errors<'a>(
        source: &'a str,
        errors: impl IntoIterator<Item = ParseError<'a>>,
    ) -> Vec<Diagnostic<'a>> {
        errors
            .into_iter()
            .map(|error| Self::parse_error(source, error))
            .collect()
    }

    /// Construct a source-aware diagnostic for a semantic verification error.
    pub fn semantic_error<'a>(
        source: &'a str,
        code: &'static str,
        message: impl Into<String>,
        span: Span,
    ) -> Diagnostic<'a> {
        Diagnostic {
            severity: DiagnosticSeverity::Error,
            code,
            message: message.into(),
            span,
            source,
        }
    }
}

/// Render source text without allowing terminal control characters to execute.
/// Tabs are expanded at eight-column stops; printable Unicode is retained.
fn render_source_segment(source: &str, initial_column: usize) -> (String, usize) {
    const TAB_WIDTH: usize = 8;

    let mut rendered = String::with_capacity(source.len());
    let mut column = initial_column;
    for character in source.chars() {
        if character == '\t' {
            let spaces = TAB_WIDTH - (column % TAB_WIDTH);
            rendered.push_str(&" ".repeat(spaces));
            column += spaces;
        } else if character.is_control() {
            let escaped = match character {
                '\0' => String::from("\\0"),
                '\n' => String::from("\\n"),
                '\r' => String::from("\\r"),
                '\x1b' => String::from("\\x1b"),
                value if (value as u32) <= 0xff => format!("\\x{:02x}", value as u32),
                value => format!("\\u{{{:x}}}", value as u32),
            };
            column += escaped.len();
            rendered.push_str(&escaped);
        } else {
            rendered.push(character);
            column += UnicodeWidthChar::width(character).unwrap_or(0);
        }
    }
    (rendered, column)
}

/// Return a token category without copying identifier or literal contents into
/// diagnostics. Source payloads remain available through the original span.
fn token_kind_label(kind: &TokenKind<'_>) -> &'static str {
    match kind {
        TokenKind::Identifier(_) => "identifier",
        TokenKind::IntLiteral(_) => "integer literal",
        TokenKind::FloatLiteral(_) => "float literal",
        TokenKind::StringLiteral { .. } => "string literal",
        TokenKind::BoolLiteral(_) => "boolean literal",
        TokenKind::LBrace => "{",
        TokenKind::RBrace => "}",
        TokenKind::LParen => "(",
        TokenKind::RParen => ")",
        TokenKind::LBracket => "[",
        TokenKind::RBracket => "]",
        TokenKind::Comma => ",",
        TokenKind::Colon => ":",
        TokenKind::Semicolon => ";",
        TokenKind::Pipe => "|",
        TokenKind::DoubleColon => "::",
        TokenKind::At => "@",
        TokenKind::Arrow => "->",
        TokenKind::ArrowFat => "=>",
        TokenKind::Equal => "=",
        TokenKind::EqualEqual => "==",
        TokenKind::NotEqual => "!=",
        TokenKind::LessThan => "<",
        TokenKind::LessEqual => "<=",
        TokenKind::GreaterThan => ">",
        TokenKind::GreaterEqual => ">=",
        TokenKind::Plus => "+",
        TokenKind::Minus => "-",
        TokenKind::Star => "*",
        TokenKind::Slash => "/",
        TokenKind::Bang => "!",
        TokenKind::AndAnd => "&&",
        TokenKind::OrOr => "||",
        TokenKind::Underscore => "_",
        TokenKind::Eof => "end of input",
    }
}

/// Clamp an arbitrary byte offset into the source and retreat to a UTF-8
/// character boundary. This normalization is rendering-only: the diagnostic's
/// original span and reported byte coordinates are never modified.
fn safe_offset(source: &str, offset: usize) -> usize {
    let mut offset = offset.min(source.len());
    while !source.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

fn line_start(source: &str, offset: usize) -> usize {
    let offset = safe_offset(source, offset);
    source[..offset].rfind('\n').map_or(0, |index| index + 1)
}

fn line_end(source: &str, offset: usize) -> usize {
    let start = line_start(source, offset);
    source[start..]
        .find('\n')
        .map_or(source.len(), |index| start + index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Lexer, Parser};

    fn malformed_diagnostic<'a>(source: &'a str, start: usize, end: usize) -> Diagnostic<'a> {
        DiagnosticEngine::semantic_error(
            source,
            "SYNTEST",
            "malformed span",
            Span::with_pos(start, end, 7, 13),
        )
    }

    #[test]
    fn nesting_limit_parse_error_uses_stable_diagnostic_code() {
        let source = "";
        let diagnostic = DiagnosticEngine::parse_error(
            source,
            ParseError::NestingLimitExceeded {
                span: Span::new(0, 0),
                limit: crate::ast::MAX_AST_NESTING_DEPTH,
            },
        );

        assert_eq!(diagnostic.code, "SYN1003");
        assert!(diagnostic.message.contains("maximum syntax nesting depth"));
    }

    #[test]
    fn rendering_is_panic_free_for_malformed_span_boundaries() {
        let source = "aé🙂\nnext";
        let malformed_spans = [
            (source.len() + 8, source.len() + 12),
            (2, 4), // start is inside the two-byte encoding of é
            (0, 2), // end is inside the two-byte encoding of é
            (0, source.len() + 1),
            (5, 2),            // reversed range
            (source.len(), 0), // reversed range at end of source
        ];

        for (start, end) in malformed_spans {
            let diagnostic = malformed_diagnostic(source, start, end);
            assert!(
                std::panic::catch_unwind(|| diagnostic.source_line()).is_ok(),
                "source_line panicked for span {start}..{end}"
            );
            assert!(
                std::panic::catch_unwind(|| diagnostic.render()).is_ok(),
                "render panicked for span {start}..{end}"
            );
            assert_eq!(diagnostic.span.start, start);
            assert_eq!(diagnostic.span.end, end);
            assert_eq!(diagnostic.byte_range(), start..end);
        }
    }

    #[test]
    fn invalid_utf8_start_retreats_to_preceding_character_boundary_for_rendering() {
        let source = "aé🙂\nnext";
        let diagnostic = malformed_diagnostic(source, 2, 4);

        assert_eq!(diagnostic.source_line(), "aé🙂");
        let rendered = diagnostic.render();
        assert!(rendered.contains(" --> 7:13 (bytes 2..4)"));
        assert!(rendered.contains("  |  ^"));
    }

    #[test]
    fn invalid_ranges_use_one_caret_without_rewriting_reported_offsets() {
        let source = "first line\nsecond";
        let diagnostic = malformed_diagnostic(source, 13, 999);
        let rendered = diagnostic.render();

        assert!(rendered.contains(" --> 7:13 (bytes 13..999)"));
        assert!(rendered.ends_with("  |   ^"));
        assert_eq!(diagnostic.span.start, 13);
        assert_eq!(diagnostic.span.end, 999);
    }

    #[test]
    fn empty_source_and_extreme_offsets_render_safely() {
        let diagnostic = malformed_diagnostic("", usize::MAX, 0);

        assert_eq!(diagnostic.source_line(), "");
        assert!(diagnostic.render().contains("(bytes "));
        assert!(diagnostic.render().ends_with("  | ^"));
    }

    #[test]
    fn valid_unicode_span_keeps_original_rendering_and_highlight_width() {
        let source = "prefix\né🙂x";
        let start = "prefix\n".len();
        let end = start + "é🙂".len();
        let diagnostic = DiagnosticEngine::semantic_error(
            source,
            "SYNTEST",
            "valid unicode span",
            Span::with_pos(start, end, 2, 1),
        );

        assert_eq!(diagnostic.source_line(), "é🙂x");
        assert_eq!(
            diagnostic.render(),
            "error[SYNTEST]: valid unicode span\n --> 2:1 (bytes 7..13)\n  | é🙂x\n  | ^^^"
        );
    }

    #[test]
    fn renders_precise_source_location() {
        let source = "fn main() {\n  return ;\n}";
        let tokens = Lexer::new(source).tokenize().unwrap();
        let mut parser = Parser::new(&tokens);
        let error = parser.parse_program().unwrap_err();
        let diagnostic = DiagnosticEngine::parse_error(source, error);

        assert_eq!(diagnostic.span.line, 2);
        assert_eq!(diagnostic.span.column, 10);
        assert_eq!(diagnostic.byte_range(), 21..22);
        assert!(diagnostic.render().contains(" --> 2:10 (bytes 21..22)"));
        assert!(diagnostic.render().contains("return ;"));
    }
    #[test]
    fn terminal_rendering_makes_control_characters_visible() {
        let source = "safe\x1b[31mRED\x1b[0m\x07\r\x08\x7f";
        let diagnostic = DiagnosticEngine::semantic_error(
            source,
            "SYNTEST",
            "control characters",
            Span::with_pos(0, source.len(), 1, 1),
        );

        let rendered = diagnostic.render();
        assert!(!rendered.contains('\x1b'));
        assert!(!rendered.contains('\x07'));
        assert!(!rendered.contains('\r'));
        assert!(!rendered.contains('\x08'));
        assert!(!rendered.contains('\x7f'));
        assert!(rendered.contains("\\x1b[31m"));
        assert!(rendered.contains("\\x07"));
        assert!(rendered.contains("\\r"));
        assert!(rendered.contains("\\x08"));
        assert!(rendered.contains("\\x7f"));
    }

    #[test]
    fn caret_alignment_expands_tabs_to_eight_column_stops() {
        let source = "\tvalue";
        let diagnostic = DiagnosticEngine::semantic_error(
            source,
            "SYNTEST",
            "tab alignment",
            Span::with_pos(1, 2, 1, 9),
        );
        assert!(diagnostic.render().ends_with("  |         ^"));
    }

    #[test]
    fn caret_alignment_uses_wide_unicode_display_columns() {
        let source = "界x";
        let diagnostic = DiagnosticEngine::semantic_error(
            source,
            "SYNTEST",
            "wide character alignment",
            Span::with_pos("界".len(), source.len(), 1, 2),
        );
        assert!(diagnostic.render().ends_with("  |   ^"));

        let wide = DiagnosticEngine::semantic_error(
            "界",
            "SYNTEST",
            "wide character highlight",
            Span::with_pos(0, "界".len(), 1, 1),
        );
        assert!(wide.render().ends_with("  | ^^"));
    }

    #[test]
    fn caret_alignment_ignores_combining_mark_display_width() {
        let source = "e\u{301}x";
        let diagnostic = DiagnosticEngine::semantic_error(
            source,
            "SYNTEST",
            "combining mark alignment",
            Span::with_pos("e\u{301}".len(), source.len(), 1, 3),
        );
        assert!(diagnostic.render().ends_with("  |  ^"));
    }

    #[test]
    fn terminal_rendering_escapes_c1_controls_and_sanitizes_messages() {
        let source = "left\u{85}right";
        let diagnostic = DiagnosticEngine::semantic_error(
            source,
            "SYNTEST",
            "message\u{9b}control",
            Span::with_pos(4, 6, 1, 5),
        );
        let rendered = diagnostic.render();
        assert!(!rendered.contains('\u{85}'));
        assert!(!rendered.contains('\u{9b}'));
        assert!(rendered.contains("\\x85"));
        assert!(rendered.contains("\\x9b"));
    }

    #[test]
    fn parser_diagnostics_do_not_copy_identifier_or_literal_payloads() {
        let source = "private_identifier";
        let error = ParseError::UnexpectedToken {
            expected: "expression",
            found: TokenKind::StringLiteral {
                raw: "private_literal",
            },
            span: Span::new(0, source.len()),
        };
        let diagnostic = DiagnosticEngine::parse_error(source, error);
        assert!(diagnostic.message.contains("string literal"));
        assert!(!diagnostic.message.contains("private_literal"));
        assert!(!diagnostic.message.contains("private_identifier"));
    }

    #[test]
    fn empty_highlight_uses_one_caret_after_tab_expansion() {
        let source = "\tvalue";
        let diagnostic = DiagnosticEngine::semantic_error(
            source,
            "SYNTEST",
            "empty span",
            Span::with_pos(1, 1, 1, 9),
        );
        assert!(diagnostic.render().ends_with("  |         ^"));
    }
}
