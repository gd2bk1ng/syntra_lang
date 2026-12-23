use syntra_lang::{Declaration, Lexer, Parser, validate_program_invariants};

fn valid_function(name: &str) -> String {
    format!("fn {name}() {{ return 7; }}")
}

fn recovered_function_names<'src>(declarations: &'src [Declaration<'_>]) -> Vec<&'src str> {
    declarations
        .iter()
        .map(|declaration| match declaration {
            Declaration::Function(function) => function.name,
            Declaration::Intent(_) => panic!("unexpected intent declaration"),
            Declaration::Rule(_) => panic!("unexpected rule declaration"),
        })
        .collect()
}

#[test]
fn nested_block_failures_recover_at_the_enclosing_declaration_boundary() {
    for nesting in 1..=32usize {
        let mut source = format!("fn broken_{nesting}() {{ let root = {{ ");
        for depth in 0..nesting {
            source.push_str(&format!("let nested_{depth} = {{ "));
        }
        source.push_str("let invalid = ; ");

        // Close every nested block expression, the root expression, and the
        // function body. Recovery must consume exactly the failed declaration.
        for _ in 0..nesting {
            source.push_str("}; ");
        }
        source.push_str("}; } ");
        source.push_str(&valid_function(&format!("after_{nesting}")));

        let tokens = Lexer::new(&source)
            .tokenize()
            .expect("nested recovery corpus must remain lexically valid");
        let mut parser = Parser::new(&tokens);
        let report = parser.parse_program_recovering();

        assert!(parser.cursor().is_eof(), "nesting={nesting}");
        assert_eq!(report.errors.len(), 1, "nesting={nesting}: {source:?}");
        assert_eq!(
            recovered_function_names(&report.program.declarations),
            vec![format!("after_{nesting}")],
            "recovery must not leak nested closing braces or swallow the next declaration; nesting={nesting}"
        );
        assert_eq!(report.program.span.start, 0);
        assert_eq!(report.program.span.end, source.len());
        validate_program_invariants(report.program, &source)
            .unwrap_or_else(|errors| panic!("nesting={nesting}: {errors:?}"));
    }
}

#[test]
fn unterminated_failed_block_does_not_promote_nested_function_text() {
    let source = concat!(
        "fn broken() { let invalid = ;\n",
        "fn apparent() { return 1; }\n",
    );
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("unterminated recovery source must lex");
    let mut parser = Parser::new(&tokens);
    let report = parser.parse_program_recovering();

    assert!(parser.cursor().is_eof());
    assert_eq!(report.errors.len(), 1);
    assert!(
        report.program.declarations.is_empty(),
        "a declaration-looking sequence inside an unterminated failed block must not be promoted"
    );
    assert_eq!(report.program.span.start, 0);
    assert_eq!(report.program.span.end, source.len());
}

#[test]
fn stray_top_level_closing_braces_and_separators_always_make_progress() {
    let source = concat!(
        "} ; ",
        "fn first() { return 1; } ",
        "} ",
        "fn last() { return 2; }",
    );
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("stray separator recovery source must lex");
    let mut parser = Parser::new(&tokens);
    let report = parser.parse_program_recovering();

    assert!(parser.cursor().is_eof());
    assert_eq!(report.errors.len(), 3);
    assert_eq!(
        recovered_function_names(&report.program.declarations),
        vec!["first", "last"]
    );
    validate_program_invariants(report.program, source)
        .expect("recovery around stray top-level tokens must retain a valid AST");
}
