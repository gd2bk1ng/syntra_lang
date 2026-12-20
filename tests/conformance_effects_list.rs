//! Public parser conformance for effects-list empty and trailing-comma forms.

use syntra_lang::{Declaration, IntentValue, Lexer, ParseError, Parser};

fn parse(source: &str) -> syntra_lang::Program<'_> {
    let tokens = Lexer::new(source).tokenize().expect("source should lex");
    Parser::new(&tokens)
        .parse_program()
        .expect("source should parse")
}

#[test]
fn sl_con_parse_001_public_parser_accepts_empty_effects_list() {
    let source = "intent mission { effects {} }";
    let program = parse(source);
    let Declaration::Intent(intent) = &program.declarations[0] else {
        panic!("expected intent");
    };
    let IntentValue::Effects(effects) = &intent.members[0].value else {
        panic!("expected effects");
    };

    assert!(effects.items.is_empty());
    assert_eq!(
        source.get(effects.span.start..effects.span.end),
        Some("effects {}")
    );
}

#[test]
fn sl_con_parse_001_public_parser_accepts_trailing_effect_separator() {
    let source = "intent mission { effects { Pure, Network, IO, } }";
    let program = parse(source);
    let Declaration::Intent(intent) = &program.declarations[0] else {
        panic!("expected intent");
    };
    let IntentValue::Effects(effects) = &intent.members[0].value else {
        panic!("expected effects");
    };

    assert_eq!(
        effects
            .items
            .iter()
            .map(|item| item.name)
            .collect::<Vec<_>>(),
        vec!["Pure", "Network", "IO"]
    );
    for item in &effects.items {
        assert_eq!(source.get(item.span.start..item.span.end), Some(item.name));
    }
    assert_eq!(
        source.get(effects.span.start..effects.span.end),
        Some("effects { Pure, Network, IO, }")
    );
}

#[test]
fn sl_con_parse_002_public_parser_rejects_non_identifier_effect_item() {
    let source = "intent mission { effects { Network, @ } }";
    let tokens = Lexer::new(source).tokenize().expect("source should lex");
    let error = Parser::new(&tokens)
        .parse_program()
        .expect_err("effect items must be identifiers");

    let ParseError::UnexpectedToken { expected, span, .. } = error else {
        panic!("expected unexpected token");
    };
    assert_eq!(expected, "effect identifier");
    assert_eq!(source.get(span.start..span.end), Some("@"));
}
