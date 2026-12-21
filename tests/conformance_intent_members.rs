//! Public cognitive-parser conformance for generic intent member forms.

use syntra_lang::{Declaration, IntentValue, Lexer, ParseError, Parser, Statement};

#[test]
fn sl_con_parse_001_public_parser_accepts_string_and_block_intent_members() {
    let source = concat!(
        "intent mission {\n",
        "  motive \"reason\"\n",
        "  workspace {\n",
        "    let value = 1;\n",
        "    backtrack { return value; }\n",
        "  }\n",
        "  action \"deploy\"\n",
        "}\n",
    );
    let tokens = Lexer::new(source).tokenize().expect("source should lex");
    let program = Parser::new(&tokens)
        .parse_program()
        .expect("generic string and block members should parse");

    let Declaration::Intent(intent) = &program.declarations[0] else {
        panic!("expected intent declaration");
    };
    assert_eq!(intent.name, "mission");
    assert_eq!(intent.members.len(), 3);

    assert!(matches!(
        intent.members[0].value,
        IntentValue::String("reason")
    ));
    assert_eq!(
        source.get(intent.members[0].span.start..intent.members[0].span.end),
        Some("motive \"reason\"")
    );

    let IntentValue::Block(block) = &intent.members[1].value else {
        panic!("expected block-valued intent member");
    };
    assert_eq!(
        source.get(intent.members[1].span.start..intent.members[1].span.end),
        Some("workspace {\n    let value = 1;\n    backtrack { return value; }\n  }")
    );
    assert_eq!(block.statements.len(), 2);
    assert!(matches!(
        block.statements[0],
        Statement::Let { name: "value", .. }
    ));
    let Statement::Backtrack { body, .. } = &block.statements[1] else {
        panic!("expected nested backtrack block");
    };
    assert!(matches!(body.statements[0], Statement::Return { .. }));

    assert!(matches!(
        intent.members[2].value,
        IntentValue::String("deploy")
    ));
    assert_eq!(
        source.get(intent.members[2].span.start..intent.members[2].span.end),
        Some("action \"deploy\"")
    );
}

#[test]
fn sl_con_parse_001_public_parser_rejects_unknown_goal_member() {
    let source = "intent mission { goal deploy { unknown 1 } }";
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("unsupported goal member spelling should lex");
    let error = Parser::new(&tokens)
        .parse_program()
        .expect_err("goal members are a closed grammar");

    let ParseError::UnexpectedToken { expected, span, .. } = error else {
        panic!("expected an unexpected-token diagnostic");
    };
    assert_eq!(expected, "description, priority, condition, or target");
    assert_eq!(source.get(span.start..span.end), Some("unknown"));
}
