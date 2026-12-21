#![no_main]

use libfuzzer_sys::fuzz_target;
use syntra_lang::{Lexer, Parser, compile_source, validate_source};

const MAX_FUZZ_INPUT_BYTES: usize = 16 * 1024;

fuzz_target!(|data: &[u8]| {
    if data.len() > MAX_FUZZ_INPUT_BYTES {
        return;
    }

    // The language API consumes UTF-8 source. Lossy conversion lets arbitrary
    // fuzzer bytes still exercise valid Unicode boundary handling safely.
    let source = String::from_utf8_lossy(data);
    let source = source.as_ref();

    if let Ok(tokens) = Lexer::new(source).tokenize() {
        let mut strict_parser = Parser::new(&tokens);
        let _ = strict_parser.parse_program();

        let mut recovering_parser = Parser::new(&tokens);
        let _ = recovering_parser.parse_program_recovering();
    }

    // Exercise the complete structural-validation and semantic-verification
    // paths through their public entry points. Rejection is an expected result.
    let _ = validate_source(source);
    let _ = compile_source(source);
});
