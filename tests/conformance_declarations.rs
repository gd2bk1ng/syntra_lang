//! Public parser conformance for the implemented top-level declaration forms.

use syntra_lang::{Declaration, Lexer, ParseError, Parser};

#[test]
fn sl_con_parse_001_public_parser_accepts_function_grad_function_rule_and_intent() {
    let source = concat!(
        "fn ordinary() {}\n",
        "@grad fn gradient(value: Float<64>) -> Float<64> { return value; }\n",
        "rule calculate(value: Integer) -> Integer { return value; }\n",
        "intent syntra { motive \"reason\" }\n",
    );
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("all declaration forms should lex");
    let mut parser = Parser::new(&tokens);
    let program = parser
        .parse_program()
        .expect("all documented top-level declaration forms should parse");

    assert_eq!(program.declarations.len(), 4);

    let Declaration::Function(ordinary) = &program.declarations[0] else {
        panic!("expected ordinary function");
    };
    assert_eq!(ordinary.name, "ordinary");
    assert!(!ordinary.grad);
    assert!(ordinary.params.is_empty());

    let Declaration::Function(gradient) = &program.declarations[1] else {
        panic!("expected gradient function");
    };
    assert_eq!(gradient.name, "gradient");
    assert!(gradient.grad);
    assert_eq!(gradient.params.len(), 1);
    assert_eq!(gradient.params[0].ty.name, "Float");
    assert_eq!(gradient.params[0].ty.arguments[0].name, "64");
    assert!(std::ptr::eq(
        gradient.name.as_ptr(),
        source["fn ordinary() {}\n@grad fn ".len()..].as_ptr()
    ));

    let Declaration::Rule(rule) = &program.declarations[2] else {
        panic!("expected rule declaration");
    };
    assert_eq!(rule.name, "calculate");
    assert_eq!(rule.params.len(), 1);
    assert_eq!(
        rule.return_type.as_ref().expect("return type").name,
        "Integer"
    );

    let Declaration::Intent(intent) = &program.declarations[3] else {
        panic!("expected intent declaration");
    };
    assert_eq!(intent.name, "syntra");
    assert_eq!(intent.members.len(), 1);
}

#[test]
fn sl_con_parse_001_public_parser_rejects_unimplemented_module_import_syntax() {
    let source = "import syntra::runtime;";
    let tokens = Lexer::new(source)
        .tokenize()
        .expect("identifier-based unsupported syntax should lex");
    let mut parser = Parser::new(&tokens);

    let error = parser
        .parse_program()
        .expect_err("module import syntax is not part of the implemented grammar");

    assert!(matches!(
        error,
        ParseError::UnexpectedToken {
            expected: "fn, intent, rule, or @grad",
            ..
        }
    ));
}
