#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    let source = String::from_utf8_lossy(input);
    let _ = hertz_parser::parse_module_ast_with_diagnostics(&source);
});
