//! Public cognitive-parser conformance for empty and repeated member blocks.

use syntra_lang::{Declaration, IntentValue, Lexer, Parser};

fn parse(source: &str) -> syntra_lang::Program<'_> {
    let tokens = Lexer::new(source).tokenize().expect("source should lex");
    Parser::new(&tokens)
        .parse_program()
        .expect("source should parse")
}

#[test]
fn sl_con_parse_001_public_parser_accepts_empty_intent_and_structured_blocks() {
    let source = concat!(
        "intent empty {}\n",
        "intent nested {\n",
        "  goal empty_goal {}\n",
        "  effects {}\n",
        "  uncertainty {}\n",
        "  governance {}\n",
        "}\n",
    );
    let program = parse(source);
    assert_eq!(program.declarations.len(), 2);

    let Declaration::Intent(empty) = &program.declarations[0] else {
        panic!("expected empty intent");
    };
    assert!(empty.members.is_empty());
    assert_eq!(
        source.get(empty.span.start..empty.span.end),
        Some("intent empty {}")
    );

    let Declaration::Intent(nested) = &program.declarations[1] else {
        panic!("expected nested intent");
    };
    assert_eq!(nested.members.len(), 4);

    let IntentValue::Goal(goal) = &nested.members[0].value else {
        panic!("expected empty goal");
    };
    assert_eq!(goal.name, "empty_goal");
    assert!(goal.members.is_empty());

    let IntentValue::Effects(effects) = &nested.members[1].value else {
        panic!("expected empty effects");
    };
    assert!(effects.items.is_empty());

    let IntentValue::Uncertainty(uncertainty) = &nested.members[2].value else {
        panic!("expected empty uncertainty");
    };
    assert!(uncertainty.members.is_empty());

    let IntentValue::Governance(governance) = &nested.members[3].value else {
        panic!("expected empty governance");
    };
    assert!(governance.members.is_empty());
}

#[test]
fn sl_con_parse_001_public_parser_preserves_repeated_member_blocks_in_source_order() {
    let source = concat!(
        "intent repeated {\n",
        "  goal deploy {}\n",
        "  effects { Pure }\n",
        "  goal deploy {}\n",
        "  effects { Network }\n",
        "  uncertainty {}\n",
        "  uncertainty { confidence 0.5 }\n",
        "  governance {}\n",
        "  governance { requires operator }\n",
        "}\n",
    );
    let program = parse(source);
    let Declaration::Intent(intent) = &program.declarations[0] else {
        panic!("expected intent");
    };

    assert_eq!(intent.members.len(), 8);
    assert_eq!(
        intent
            .members
            .iter()
            .map(|member| member.name)
            .collect::<Vec<_>>(),
        vec![
            "goal",
            "effects",
            "goal",
            "effects",
            "uncertainty",
            "uncertainty",
            "governance",
            "governance",
        ]
    );

    let goals: Vec<_> = intent
        .members
        .iter()
        .filter_map(|member| {
            if let IntentValue::Goal(goal) = &member.value {
                Some(goal)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(goals.len(), 2);
    assert_eq!(goals[0].name, goals[1].name);
    assert!(goals[0].span.start < goals[1].span.start);

    let effects: Vec<_> = intent
        .members
        .iter()
        .filter_map(|member| {
            if let IntentValue::Effects(effects) = &member.value {
                Some(effects)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(effects.len(), 2);
    assert_eq!(effects[0].items[0].name, "Pure");
    assert_eq!(effects[1].items[0].name, "Network");

    assert!(matches!(
        intent.members[4].value,
        IntentValue::Uncertainty(_)
    ));
    let IntentValue::Uncertainty(second_uncertainty) = &intent.members[5].value else {
        panic!("expected second uncertainty block");
    };
    assert_eq!(second_uncertainty.members.len(), 1);

    assert!(matches!(
        intent.members[6].value,
        IntentValue::Governance(_)
    ));
    let IntentValue::Governance(second_governance) = &intent.members[7].value else {
        panic!("expected second governance block");
    };
    assert_eq!(second_governance.members.len(), 1);
}
