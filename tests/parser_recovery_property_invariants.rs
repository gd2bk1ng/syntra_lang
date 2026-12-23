use syntra_lang::{Declaration, Lexer, ParseError, Parser, Span, validate_program_invariants};

#[derive(Clone, Copy)]
struct DeterministicRng(u64);

impl DeterministicRng {
    fn next(&mut self) -> u64 {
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

fn error_span(error: &ParseError<'_>) -> Span {
    match error {
        ParseError::UnexpectedEof { span, .. }
        | ParseError::UnexpectedToken { span, .. }
        | ParseError::NestingLimitExceeded { span, .. } => *span,
    }
}

fn assert_span_invariants(source: &str, span: Span) {
    assert!(span.start <= span.end, "reversed span: {span:?}");
    assert!(span.end <= source.len(), "span exceeds source: {span:?}");
    assert!(
        source.is_char_boundary(span.start),
        "invalid span start: {span:?}"
    );
    assert!(
        source.is_char_boundary(span.end),
        "invalid span end: {span:?}"
    );
    assert_eq!(
        (span.line, span.column),
        expected_position(source, span.start),
        "incorrect source position: {span:?}"
    );
}

fn valid_function(name: &str, value: usize) -> String {
    format!("fn {name}() {{ return {value}; }}")
}

fn malformed_fragment(kind: usize, index: usize) -> String {
    match kind {
        0 => format!("fn broken_{index}() {{ let value = ; }}"),
        1 => format!("fn broken_{index}() {{ return 1 }}"),
        2 => format!("fn broken_{index}(value Int) {{}}"),
        3 => format!("unknown_{index};"),
        4 => format!("fn broken_{index}() {{ return (1 + ; }}"),
        _ => format!("fn broken_{index}() {{ let x = 1; return; }}"),
    }
}

fn function_name<'src>(declaration: &Declaration<'src>) -> &'src str {
    match declaration {
        Declaration::Function(function) => function.name,
        Declaration::Intent(_) => panic!("generated recovery corpus must not produce intents"),
        Declaration::Rule(_) => panic!("generated recovery corpus must not produce rules"),
    }
}

#[test]
fn generated_recovery_sequences_terminate_preserve_valid_declarations_and_validate_ast() {
    const SEPARATORS: &[&str] = &[
        "\n",
        "\n// recovery boundary α\n",
        " /* generated seam 東京 */ ",
        "\n/* seam */\n",
        "\t",
    ];

    let mut rng = DeterministicRng(0x7265_636f_7665_7279);
    let mut total_valid = 0usize;
    let mut total_errors = 0usize;

    for case_index in 0..256usize {
        let mut source = String::new();
        let mut expected_names = vec![format!("prefix_{case_index}")];
        let mut expected_errors = 0usize;

        source.push_str(&valid_function(&expected_names[0], case_index));
        source.push_str(SEPARATORS[rng.index(SEPARATORS.len())]);

        // Every case includes a malformed declaration between valid ones.
        let mandatory_bad = malformed_fragment(case_index % 6, case_index);
        source.push_str(&mandatory_bad);
        expected_errors += 1;
        source.push_str(SEPARATORS[rng.index(SEPARATORS.len())]);

        let fragment_count = 1 + rng.index(10);
        for fragment_index in 0..fragment_count {
            if rng.index(3) == 0 {
                let name = format!("good_{case_index}_{fragment_index}");
                source.push_str(&valid_function(&name, rng.index(100_000)));
                expected_names.push(name);
            } else {
                source.push_str(&malformed_fragment(
                    rng.index(6),
                    case_index * 16 + fragment_index,
                ));
                expected_errors += 1;
            }
            source.push_str(SEPARATORS[rng.index(SEPARATORS.len())]);
        }

        let suffix_name = format!("suffix_{case_index}");
        source.push_str(&valid_function(&suffix_name, case_index + 1));
        expected_names.push(suffix_name);

        let tokens = Lexer::new(&source)
            .tokenize()
            .expect("generated recovery corpus must remain lexically valid");
        let strict = Parser::new(&tokens).parse_program();
        assert!(
            strict.is_err(),
            "strict parsing should reject generated malformed case {case_index}"
        );

        let mut parser = Parser::new(&tokens);
        let report = parser.parse_program_recovering();

        assert!(
            parser.cursor().is_eof(),
            "recovery must consume through EOF in case {case_index}"
        );
        assert!(
            report.errors.len() <= tokens.len(),
            "error count must remain bounded by token count in case {case_index}"
        );
        assert_eq!(
            report.errors.len(),
            expected_errors,
            "one diagnostic per malformed declaration in case {case_index}: {source:?}"
        );

        for error in &report.errors {
            assert_span_invariants(&source, error_span(error));
        }
        assert_span_invariants(&source, report.program.span);
        assert_eq!(
            (report.program.span.start, report.program.span.end),
            (0, source.len()),
            "recovered program must retain whole-source provenance"
        );

        let actual_names: Vec<&str> = report
            .program
            .declarations
            .iter()
            .map(function_name)
            .collect();
        let expected_refs: Vec<&str> = expected_names.iter().map(String::as_str).collect();
        assert_eq!(
            actual_names, expected_refs,
            "recovery must preserve valid declarations in source order for case {case_index}"
        );

        let validated = validate_program_invariants(report.program, &source)
            .unwrap_or_else(|errors| {
                panic!(
                    "recovered AST must satisfy structural invariants in case {case_index}: {errors:?}"
                )
            });
        assert_eq!(
            validated.program().declarations.len(),
            expected_names.len(),
            "validated recovered AST must retain all valid declarations"
        );

        total_valid += expected_names.len();
        total_errors += expected_errors;
    }

    assert!(total_valid >= 512);
    assert!(total_errors >= 256);
}

#[test]
fn valid_generated_programs_match_strict_and_recovering_parse_results() {
    let mut rng = DeterministicRng(0x7661_6c69_645f_7061);

    for case_index in 0..512usize {
        let function_count = 1 + rng.index(12);
        let mut source = String::new();

        for function_index in 0..function_count {
            if function_index > 0 {
                source.push_str(if rng.index(2) == 0 {
                    "\n"
                } else {
                    " /* gap */ "
                });
            }
            let name = format!("f_{case_index}_{function_index}");
            source.push_str(&valid_function(&name, rng.index(1_000_000)));
        }

        let tokens = Lexer::new(&source)
            .tokenize()
            .expect("valid generated program must lex");
        let strict = Parser::new(&tokens)
            .parse_program()
            .expect("valid generated program must parse strictly");

        let mut recovering_parser = Parser::new(&tokens);
        let recovered = recovering_parser.parse_program_recovering();

        assert!(recovered.errors.is_empty(), "case {case_index}");
        assert!(recovering_parser.cursor().is_eof(), "case {case_index}");
        assert_eq!(recovered.program, strict, "case {case_index}");

        validate_program_invariants(recovered.program, &source).unwrap_or_else(|errors| {
            panic!("valid AST invariants failed in case {case_index}: {errors:?}")
        });
    }
}
