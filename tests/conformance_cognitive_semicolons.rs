//! Public cognitive-parser conformance for optional structured-member semicolons.

use syntra_lang::{
    Declaration, GoalMember, GovernanceMember, IntentValue, Lexer, Parser, UncertaintyMember,
};

#[test]
fn sl_con_parse_001_public_parser_accepts_optional_semicolons_in_cognitive_members() {
    let source = concat!(
        "intent mission {\n",
        "  goal deploy {\n",
        "    description \"safe release\";\n",
        "    priority 1;\n",
        "    condition ready;\n",
        "    target deploy();\n",
        "  }\n",
        "  uncertainty {\n",
        "    confidence 0.9;\n",
        "    assumption \"staging matches production\";\n",
        "    evidence assess();\n",
        "    source \"telemetry\";\n",
        "  }\n",
        "  governance {\n",
        "    requires operator;\n",
        "    approval reviewer;\n",
        "    policy \"production-change\";\n",
        "    constraint risk <= 0.8;\n",
        "  }\n",
        "}\n",
    );
    let tokens = Lexer::new(source).tokenize().expect("source should lex");
    let program = Parser::new(&tokens)
        .parse_program()
        .expect("structured cognitive members accept optional semicolons");

    let Declaration::Intent(intent) = &program.declarations[0] else {
        panic!("expected intent");
    };
    assert_eq!(intent.members.len(), 3);

    let IntentValue::Goal(goal) = &intent.members[0].value else {
        panic!("expected goal");
    };
    assert_eq!(goal.members.len(), 4);
    for member in &goal.members {
        let span = match member {
            GoalMember::Description { span, .. }
            | GoalMember::Priority { span, .. }
            | GoalMember::Condition { span, .. }
            | GoalMember::Target { span, .. } => *span,
        };
        assert_eq!(source.as_bytes().get(span.end), Some(&b';'));
        assert!(source.get(span.start..span.end).is_some());
    }

    let IntentValue::Uncertainty(uncertainty) = &intent.members[1].value else {
        panic!("expected uncertainty");
    };
    assert_eq!(uncertainty.members.len(), 4);
    for member in &uncertainty.members {
        let span = match member {
            UncertaintyMember::Confidence { span, .. }
            | UncertaintyMember::Assumption { span, .. }
            | UncertaintyMember::Evidence { span, .. }
            | UncertaintyMember::Source { span, .. } => *span,
            UncertaintyMember::Claim(claim) => claim.span,
        };
        assert_eq!(source.as_bytes().get(span.end), Some(&b';'));
        assert!(source.get(span.start..span.end).is_some());
    }

    let IntentValue::Governance(governance) = &intent.members[2].value else {
        panic!("expected governance");
    };
    assert_eq!(governance.members.len(), 4);
    for member in &governance.members {
        let span = match member {
            GovernanceMember::Requires { span, .. }
            | GovernanceMember::Approval { span, .. }
            | GovernanceMember::Policy { span, .. }
            | GovernanceMember::Constraint { span, .. } => *span,
        };
        assert_eq!(source.as_bytes().get(span.end), Some(&b';'));
        assert!(source.get(span.start..span.end).is_some());
    }
}

#[test]
fn sl_con_parse_002_public_parser_rejects_semicolon_after_structured_intent_member() {
    let source = "intent mission { goal deploy { description \"safe\" }; }";
    let tokens = Lexer::new(source).tokenize().expect("source should lex");
    let error = Parser::new(&tokens)
        .parse_program()
        .expect_err("a semicolon after the whole goal member block is not accepted");

    let syntra_lang::ParseError::UnexpectedToken { expected, span, .. } = error else {
        panic!("expected unexpected-token error");
    };
    assert_eq!(expected, "intent member");
    assert_eq!(source.get(span.start..span.end), Some(";"));
}

#[test]
fn sl_con_parse_001_public_parser_accepts_cognitive_members_without_semicolons() {
    let source = concat!(
        "intent mission {\n",
        "  goal deploy {\n",
        "    description \"safe release\"\n",
        "    priority 1\n",
        "    condition ready\n",
        "    target deploy()\n",
        "  }\n",
        "  uncertainty {\n",
        "    confidence 0.9\n",
        "    assumption \"staging matches production\"\n",
        "    evidence assess()\n",
        "    source \"telemetry\"\n",
        "  }\n",
        "  governance {\n",
        "    requires operator\n",
        "    approval reviewer\n",
        "    policy \"production-change\"\n",
        "    constraint risk <= 0.8\n",
        "  }\n",
        "}\n",
    );
    let tokens = Lexer::new(source).tokenize().expect("source should lex");
    let program = Parser::new(&tokens)
        .parse_program()
        .expect("structured cognitive members also parse without semicolons");

    let Declaration::Intent(intent) = &program.declarations[0] else {
        panic!("expected intent");
    };
    assert_eq!(intent.members.len(), 3);

    let IntentValue::Goal(goal) = &intent.members[0].value else {
        panic!("expected goal");
    };
    assert_eq!(goal.members.len(), 4);

    let IntentValue::Uncertainty(uncertainty) = &intent.members[1].value else {
        panic!("expected uncertainty");
    };
    assert_eq!(uncertainty.members.len(), 4);

    let IntentValue::Governance(governance) = &intent.members[2].value else {
        panic!("expected governance");
    };
    assert_eq!(governance.members.len(), 4);
}
