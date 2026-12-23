use syntra_lang::{LexError, Lexer, Span, Token, TokenKind};

#[derive(Debug, PartialEq, Eq)]
enum LexErrorKind {
    UnexpectedCharacter,
    UnterminatedString,
    InvalidEscape,
    UnterminatedBlockComment,
    InvalidNumber,
}

fn error_kind(error: &LexError<'_>) -> LexErrorKind {
    match error {
        LexError::UnexpectedCharacter { .. } => LexErrorKind::UnexpectedCharacter,
        LexError::UnterminatedString { .. } => LexErrorKind::UnterminatedString,
        LexError::InvalidEscape { .. } => LexErrorKind::InvalidEscape,
        LexError::UnterminatedBlockComment { .. } => LexErrorKind::UnterminatedBlockComment,
        LexError::InvalidNumber { .. } => LexErrorKind::InvalidNumber,
    }
}

#[derive(Clone, Copy)]
struct DeterministicRng(u64);

impl DeterministicRng {
    fn next(&mut self) -> u64 {
        // xorshift64*: deterministic, dependency-free, and reproducible.
        let mut value = self.0;
        value ^= value >> 12;
        value ^= value << 25;
        value ^= value >> 27;
        self.0 = value;
        value.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    fn index(&mut self, upper_exclusive: usize) -> usize {
        debug_assert!(upper_exclusive > 0);
        (self.next() as usize) % upper_exclusive
    }
}

fn expected_position(source: &str, byte_offset: usize) -> (usize, usize) {
    assert!(source.is_char_boundary(byte_offset));
    source[..byte_offset]
        .chars()
        .fold((1, 1), |(line, column), ch| {
            if ch == '\n' {
                (line + 1, 1)
            } else {
                (line, column + 1)
            }
        })
}

fn assert_span_invariants(source: &str, span: Span) {
    assert!(span.start <= span.end, "reversed span: {span:?}");
    assert!(
        span.end <= source.len(),
        "span exceeds source length: {span:?}, source length {}",
        source.len()
    );
    assert!(
        source.is_char_boundary(span.start),
        "span starts inside a UTF-8 code point: {span:?}"
    );
    assert!(
        source.is_char_boundary(span.end),
        "span ends inside a UTF-8 code point: {span:?}"
    );

    let expected = expected_position(source, span.start);
    assert_eq!(
        (span.line, span.column),
        expected,
        "incorrect source position for span {span:?} in {source:?}"
    );
}

fn assert_token_invariants(source: &str, tokens: &[Token<'_>]) {
    assert!(!tokens.is_empty(), "successful tokenization must emit EOF");

    let mut previous_end = 0;
    let mut eof_count = 0;

    for (index, token) in tokens.iter().enumerate() {
        assert_span_invariants(source, token.span);

        if token.kind == TokenKind::Eof {
            eof_count += 1;
            assert_eq!(index, tokens.len() - 1, "EOF must be the final token");
            assert_eq!(token.span.start, source.len());
            assert_eq!(token.span.end, source.len());
            assert_eq!(token.lexeme, "");
        } else {
            assert!(
                token.span.start < token.span.end,
                "non-EOF token must consume source: {token:?}"
            );
            assert!(
                previous_end <= token.span.start,
                "token spans overlap or move backwards: {token:?}"
            );
            let expected_lexeme = &source[token.span.start..token.span.end];
            assert_eq!(
                token.lexeme, expected_lexeme,
                "token lexeme must be an exact source slice"
            );
            assert_eq!(
                token.lexeme.as_ptr(),
                expected_lexeme.as_ptr(),
                "non-EOF token lexeme must borrow the original source buffer"
            );
            previous_end = token.span.end;
        }
    }

    assert_eq!(
        eof_count, 1,
        "successful tokenization emits exactly one EOF"
    );
}

fn assert_error_invariants(source: &str, error: &LexError<'_>) {
    let span = match error {
        LexError::UnexpectedCharacter { span, .. }
        | LexError::UnterminatedString { span }
        | LexError::InvalidEscape { span, .. }
        | LexError::UnterminatedBlockComment { span }
        | LexError::InvalidNumber { span, .. } => *span,
    };

    assert_span_invariants(source, span);
    assert!(span.start < span.end, "lexical errors must identify source");
}

fn assert_lexer_contract(source: &str) -> bool {
    match Lexer::new(source).tokenize() {
        Ok(tokens) => {
            assert_token_invariants(source, &tokens);

            // The streaming API and the collecting API must expose the same
            // token sequence for every successfully tokenized source.
            let mut streaming = Lexer::new(source);
            let mut streamed_tokens = Vec::new();
            loop {
                let token = streaming
                    .next_token()
                    .expect("streaming lexer must agree with tokenize");
                let is_eof = token.kind == TokenKind::Eof;
                streamed_tokens.push(token);
                if is_eof {
                    break;
                }
            }
            assert_eq!(tokens, streamed_tokens, "API disagreement for {source:?}");
            true
        }
        Err(error) => {
            assert_error_invariants(source, &error);

            // The collecting API can consume valid tokens before it encounters
            // an error. Advance the streaming API until that same first error.
            let mut streaming = Lexer::new(source);
            loop {
                match streaming.next_token() {
                    Ok(token) => assert_ne!(
                        token.kind,
                        TokenKind::Eof,
                        "streaming lexer reached EOF after tokenize reported an error for {source:?}"
                    ),
                    Err(streamed_error) => {
                        assert_eq!(
                            error, streamed_error,
                            "error API disagreement for {source:?}"
                        );
                        break;
                    }
                }
            }
            false
        }
    }
}

#[test]
fn every_lexical_error_variant_has_a_valid_source_span() {
    let cases = [
        ("$", LexErrorKind::UnexpectedCharacter),
        ("\"unterminated", LexErrorKind::UnterminatedString),
        (r#""bad\q""#, LexErrorKind::InvalidEscape),
        ("/* unterminated", LexErrorKind::UnterminatedBlockComment),
        ("1.", LexErrorKind::InvalidNumber),
    ];

    for (source, expected_kind) in cases {
        let error = Lexer::new(source)
            .tokenize()
            .expect_err("targeted source must exercise its lexical error");
        assert_eq!(error_kind(&error), expected_kind, "source: {source:?}");
        assert_error_invariants(source, &error);
    }
}

#[test]
fn generated_unicode_inputs_preserve_span_and_error_provenance() {
    const ALPHABET: &[char] = &[
        'a', 'Z', '_', '0', '7', '.', ',', ';', ':', '@', '{', '}', '(', ')', '[', ']', '+', '-',
        '*', '/', '!', '=', '<', '>', '&', '|', '"', '\\', ' ', '\t', '\n', '\r', '\0', '$', '#',
        'α', 'β', '東', '京', '終', 'e', '\u{0301}', '\u{2003}', '\u{200b}', '🙂', '\u{202e}',
    ];

    let mut rng = DeterministicRng(0x5eed_cafe_f00d_2026);
    let mut successful = 0usize;
    let mut rejected = 0usize;

    for case_index in 0..1_024 {
        let length = rng.index(129);
        let mut source = String::with_capacity(length * 4);
        for _ in 0..length {
            source.push(ALPHABET[rng.index(ALPHABET.len())]);
        }

        if assert_lexer_contract(&source) {
            successful += 1;
        } else {
            rejected += 1;
        }

        assert!(
            source.len() <= 516,
            "generated case {case_index} exceeded the intended bound"
        );
    }

    assert!(successful > 0, "generated cases must include valid sources");
    assert!(
        rejected > 0,
        "generated cases must include rejected sources"
    );
}

#[test]
fn generated_token_and_comment_fragments_preserve_span_and_api_contracts() {
    const FRAGMENTS: &[&str] = &[
        "alpha",
        "東京",
        "e\u{301}",
        "_value",
        "true",
        "false",
        "0",
        "1_234",
        "18446744073709551615",
        "0.5",
        ".25",
        "1.2_3",
        "::",
        "->",
        "=>",
        "&&",
        "||",
        "!=",
        "<=",
        ">=",
        "// comment 東京\n",
        "/* block\ncomment */",
        "\"escaped\\ntext\"",
        "\"emoji 🙂\"",
        "{",
        "}",
        "(",
        ")",
        "[",
        "]",
        ":",
        ";",
        ",",
        "@",
        "\u{2003}",
        "\t",
        "\r\n",
    ];
    const SEPARATORS: &[&str] = &["", " ", "\n", "\t", "\r\n", " /* gap 東京 */ ", "\u{2003}"];

    let mut rng = DeterministicRng(0x1234_5678_9abc_def0);
    let mut successful = 0usize;
    let mut rejected = 0usize;

    for _ in 0..512 {
        let fragment_count = 1 + rng.index(48);
        let mut source = String::new();
        for _ in 0..fragment_count {
            source.push_str(FRAGMENTS[rng.index(FRAGMENTS.len())]);
            source.push_str(SEPARATORS[rng.index(SEPARATORS.len())]);
        }

        if assert_lexer_contract(&source) {
            successful += 1;
        } else {
            rejected += 1;
        }
    }

    assert!(successful > 0, "fragment cases must include valid sources");
    assert!(rejected > 0, "fragment cases must include lexical errors");
}
