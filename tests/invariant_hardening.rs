use syntra_lang::{
    AstArtifactKind, AstInvariantKind, Block, Declaration, Function, Lexer, Literal, Program,
    ProvenanceId, Span, Statement, validate_program_invariants, validate_source,
};

fn parse(source: &str) -> Program<'_> {
    let tokens = Lexer::new(source).tokenize().expect("lexing succeeds");
    let mut parser = syntra_lang::Parser::new(&tokens);
    parser.parse_program().expect("parsing succeeds")
}

fn kinds(report: &syntra_lang::AstInvariantReport<'_>) -> Vec<AstInvariantKind> {
    report.errors.iter().map(|error| error.kind).collect()
}

#[test]
fn validated_program_owns_context_scoped_ast_provenance() {
    let source = "fn compute() {}";
    let first = validate_source(source).expect("first source validation succeeds");
    let second = validate_source(source).expect("second source validation succeeds");

    let index = first.provenance();
    assert_ne!(index.context(), second.provenance().context());
    assert_eq!(index.records().len(), 2);

    let program_record = &index.records()[0];
    assert_eq!(program_record.kind(), syntra_lang::AstArtifactKind::Program);
    assert_eq!(
        program_record.node().id(),
        ProvenanceId::new(index.context(), 0)
    );
    assert_eq!(program_record.node().origin().span(), first.program().span);
    assert_eq!(
        program_record.node().trust().level(),
        syntra_lang::ProvenanceTrustLevel::Asserted
    );

    let declaration_record = &index.records()[1];
    assert_eq!(
        declaration_record.kind(),
        syntra_lang::AstArtifactKind::Function
    );
    assert_eq!(
        declaration_record.node().id(),
        ProvenanceId::new(index.context(), 1)
    );
    assert_eq!(
        declaration_record.node().origin().span(),
        match &first.program().declarations[0] {
            syntra_lang::Declaration::Function(function) => function.span,
            _ => panic!("expected function declaration"),
        }
    );
    assert!(index.get(declaration_record.node().id()).is_some());

    let foreign_id = ProvenanceId::new(second.provenance().context(), 1);
    assert!(index.get(foreign_id).is_none());
}

#[test]
fn recursive_ast_provenance_indexes_nested_nodes_in_preorder() {
    let source = concat!(
        "fn f(value: Map<String, Vec<Int<64>>>) -> Result {\n",
        "  let x = 1 + 2 * 3;\n",
        "  let y = -x;\n",
        "  backtrack { return x; }\n",
        "  return x;\n",
        "}\n",
        "rule check(input: Int<64>) -> Bool {\n",
        "  return input;\n",
        "}\n",
        "intent mission {\n",
        "  goal deploy {\n",
        "    description \"controlled deployment\"\n",
        "    priority 1\n",
        "    condition assert_confidence(signal)\n",
        "    target dispatch_network_command(resolve(signal))\n",
        "  }\n",
        "  effects { DispatchNetworkCommand, ReadTelemetry }\n",
        "  uncertainty { confidence 0.95; assumption \"telemetry\"; evidence signal; source \"sensor\" }\n",
        "  governance { requires operator; approval operator; policy safe; constraint risk <= 0.8 }\n",
        "}\n",
    );

    let validated = validate_source(source).expect("nested source validation succeeds");
    let index = validated.provenance();

    let expected = [
        AstArtifactKind::Program,
        AstArtifactKind::Function,
        AstArtifactKind::Parameter,
        AstArtifactKind::TypeRef,
        AstArtifactKind::TypeRef,
        AstArtifactKind::TypeRef,
        AstArtifactKind::TypeRef,
        AstArtifactKind::TypeRef,
        AstArtifactKind::TypeRef,
        AstArtifactKind::Block,
        AstArtifactKind::Statement,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
        AstArtifactKind::Statement,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
        AstArtifactKind::Statement,
        AstArtifactKind::Block,
        AstArtifactKind::Statement,
        AstArtifactKind::Expression,
        AstArtifactKind::Statement,
        AstArtifactKind::Expression,
        AstArtifactKind::Rule,
        AstArtifactKind::Parameter,
        AstArtifactKind::TypeRef,
        AstArtifactKind::TypeRef,
        AstArtifactKind::Block,
        AstArtifactKind::Statement,
        AstArtifactKind::Expression,
        AstArtifactKind::Intent,
        AstArtifactKind::IntentMember,
        AstArtifactKind::Goal,
        AstArtifactKind::GoalMember,
        AstArtifactKind::GoalMember,
        AstArtifactKind::Expression,
        AstArtifactKind::GoalMember,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
        AstArtifactKind::GoalMember,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
        AstArtifactKind::IntentMember,
        AstArtifactKind::Effects,
        AstArtifactKind::EffectItem,
        AstArtifactKind::EffectItem,
        AstArtifactKind::IntentMember,
        AstArtifactKind::Uncertainty,
        AstArtifactKind::UncertaintyMember,
        AstArtifactKind::Expression,
        AstArtifactKind::UncertaintyMember,
        AstArtifactKind::UncertaintyMember,
        AstArtifactKind::Expression,
        AstArtifactKind::UncertaintyMember,
        AstArtifactKind::IntentMember,
        AstArtifactKind::Governance,
        AstArtifactKind::GovernanceMember,
        AstArtifactKind::GovernanceMember,
        AstArtifactKind::GovernanceMember,
        AstArtifactKind::GovernanceMember,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
        AstArtifactKind::Expression,
    ];

    assert_eq!(index.records().len(), expected.len());

    for (local, (record, kind)) in index.records().iter().zip(expected).enumerate() {
        assert_eq!(record.kind(), kind);
        assert_eq!(record.node().id(), ProvenanceId::new(index.context(), local as u64));
        assert_eq!(record.node().origin().context(), index.context());
        assert_eq!(
            record.node().trust().level(),
            syntra_lang::ProvenanceTrustLevel::Asserted
        );
        assert_eq!(index.get(record.node().id()), Some(record));
    }
}

#[test]
fn valid_ast_passes_invariant_validation() {
    let source = concat!(
        "fn f(value: Map<String, Vec<Int<64>>>) -> Result {\n",
        "  let x = 1 + 2 * 3;\n",
        "  backtrack { return x; }\n",
        "  return x;\n",
        "}\n",
        "intent mission {\n",
        "  goal deploy {\n",
        "    description \"controlled deployment\"\n",
        "    priority 1\n",
        "    condition assert_confidence(signal)\n",
        "    target dispatch_network_command(resolve(signal))\n",
        "  }\n",
        "  effects { DispatchNetworkCommand }\n",
        "  uncertainty { confidence 0.95; assumption \"telemetry\" }\n",
        "  governance { requires operator; constraint risk <= 0.8 }\n",
        "}\n",
    );

    let program = parse(source);
    assert!(validate_program_invariants(program, source).is_ok());
}

#[test]
fn catches_inverted_and_out_of_bounds_spans() {
    let source = "fn f() { return 1; }";
    let program = Program {
        declarations: vec![],
        span: Span::new(20, 10),
    };

    let report = validate_program_invariants(program, source).expect_err("invalid span must fail");
    assert_eq!(report.errors.len(), 1);
    assert_eq!(report.errors[0].kind, AstInvariantKind::InvalidSpanBounds);

    let program = Program {
        declarations: vec![],
        span: Span::new(0, source.len() + 1),
    };

    let report =
        validate_program_invariants(program, source).expect_err("out-of-bounds span must fail");
    assert_eq!(report.errors.len(), 1);
    assert_eq!(report.errors[0].kind, AstInvariantKind::InvalidSpanBounds);
}

#[test]
fn catches_utf8_mid_character_spans() {
    let source = "é";
    let program = Program {
        declarations: vec![],
        span: Span::new(0, 1),
    };

    let report =
        validate_program_invariants(program, source).expect_err("mid-character span must fail");
    assert_eq!(report.errors.len(), 1);
    assert_eq!(
        report.errors[0].kind,
        AstInvariantKind::Utf8BoundaryViolation
    );
}

#[test]
fn catches_child_containment_violation() {
    let source = "fn f() { return 1; }";
    let body = Block {
        statements: vec![],
        span: Span::new(9, 20),
    };
    let function = Function {
        name: "f",
        params: vec![],
        return_type: None,
        body,
        span: Span::new(0, 8),
        grad: false,
    };
    let program = Program {
        declarations: vec![Declaration::Function(function)],
        span: Span::new(0, source.len()),
    };

    let report =
        validate_program_invariants(program, source).expect_err("child outside parent must fail");
    assert!(kinds(&report).contains(&AstInvariantKind::ContainmentViolation));
}

#[test]
fn catches_overlapping_declarations() {
    let source = "fn a() {} fn b() {}";
    let first = Function {
        name: "a",
        params: vec![],
        return_type: None,
        body: Block {
            statements: vec![],
            span: Span::new(8, 10),
        },
        span: Span::new(0, 10),
        grad: false,
    };
    let second = Function {
        name: "b",
        params: vec![],
        return_type: None,
        body: Block {
            statements: vec![],
            span: Span::new(18, 20),
        },
        span: Span::new(9, 20),
        grad: false,
    };
    let program = Program {
        declarations: vec![Declaration::Function(first), Declaration::Function(second)],
        span: Span::new(0, source.len()),
    };

    let report = validate_program_invariants(program, source).expect_err("overlap must fail");
    assert!(kinds(&report).contains(&AstInvariantKind::SiblingOrderViolation));
}

#[test]
fn catches_empty_non_empty_construct_span() {
    let source = "fn f() {}";
    let function = Function {
        name: "f",
        params: vec![],
        return_type: None,
        body: Block {
            statements: vec![],
            span: Span::new(7, 9),
        },
        span: Span::new(0, 0),
        grad: false,
    };
    let program = Program {
        declarations: vec![Declaration::Function(function)],
        span: Span::new(0, source.len()),
    };

    let report =
        validate_program_invariants(program, source).expect_err("empty function span must fail");
    assert!(kinds(&report).contains(&AstInvariantKind::EmptyNodeSpan));
}

#[test]
fn catches_nested_statement_ordering() {
    let source = "fn f() { return 1; return 2; }";
    let statements = vec![
        Statement::Return {
            value: syntra_lang::Expression::Literal(Literal::Integer(1), Span::new(17, 18)),
            span: Span::new(10, 19),
        },
        Statement::Return {
            value: syntra_lang::Expression::Literal(Literal::Integer(2), Span::new(27, 28)),
            span: Span::new(18, 29),
        },
    ];
    let function = Function {
        name: "f",
        params: vec![],
        return_type: None,
        body: Block {
            statements,
            span: Span::new(8, 31),
        },
        span: Span::new(0, source.len()),
        grad: false,
    };
    let program = Program {
        declarations: vec![Declaration::Function(function)],
        span: Span::new(0, source.len()),
    };

    let report =
        validate_program_invariants(program, source).expect_err("overlapping statements must fail");
    assert!(kinds(&report).contains(&AstInvariantKind::SiblingOrderViolation));
}

#[test]
fn catches_borrowed_text_from_another_source_buffer() {
    let source = "fn f() {}";
    let foreign_source = String::from("f");
    let function = Function {
        name: foreign_source.as_str(),
        params: vec![],
        return_type: None,
        body: Block {
            statements: vec![],
            span: Span::new(8, 10),
        },
        span: Span::new(0, source.len()),
        grad: false,
    };
    let program = Program {
        declarations: vec![Declaration::Function(function)],
        span: Span::new(0, source.len()),
    };

    let report = validate_program_invariants(program, source)
        .expect_err("foreign borrowed text must fail provenance validation");
    assert!(kinds(&report).contains(&AstInvariantKind::SourceProvenanceViolation));
}

#[test]
fn catches_borrowed_text_outside_its_enclosing_node() {
    let source = "fn first() {} fn second() {}";
    let foreign_name = &source[14..20];
    let function = Function {
        name: foreign_name,
        params: vec![],
        return_type: None,
        body: Block {
            statements: vec![],
            span: Span::new(11, 13),
        },
        span: Span::new(0, 13),
        grad: false,
    };
    let program = Program {
        declarations: vec![Declaration::Function(function)],
        span: Span::new(0, 13),
    };

    let report = validate_program_invariants(program, source)
        .expect_err("borrowed text outside its node span must fail provenance validation");
    assert!(kinds(&report).contains(&AstInvariantKind::SourceProvenanceViolation));
}
