use std::fs;
use std::path::PathBuf;

use hertz_mir::{lower_module, verify_module};
use hertz_semantic::{check_module, lower_source};

fn fixture_path(group: &str, name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/ownership")
        .join(group)
        .join(name)
}

fn read_fixture(group: &str, name: &str) -> String {
    fs::read_to_string(fixture_path(group, name)).expect("ownership fixture must be readable")
}

#[test]
fn ownership_pass_fixtures_typecheck_lower_and_verify() {
    for name in [
        "shared_borrow.hz",
        "mutable_borrow.hz",
        "shared_reborrow.hz",
        "copy_scalar.hz",
        "borrowed_parameter_call.hz",
    ] {
        let source = read_fixture("pass", name);
        let semantic = lower_source(&source)
            .unwrap_or_else(|errors| panic!("{name} should lower: {errors:#?}"));
        let checked = check_module(&semantic)
            .unwrap_or_else(|errors| panic!("{name} should typecheck: {errors:#?}"));
        let mir = lower_module(&semantic, &checked)
            .unwrap_or_else(|errors| panic!("{name} should lower to MIR: {errors:#?}"));
        verify_module(&mir).unwrap_or_else(|errors| panic!("{name} should verify: {errors:#?}"));
    }
}

#[test]
fn ownership_fail_fixtures_emit_expected_diagnostic_codes() {
    let cases = [
        ("shared_mutable_conflict.hz", "HRT2210"),
        ("mutable_reborrow_from_shared.hz", "HRT2003"),
        ("borrowed_return.hz", "HRT2003"),
    ];
    for (name, expected_code) in cases {
        let source = read_fixture("fail", name);
        let semantic = lower_source(&source).unwrap_or_else(|errors| {
            panic!("{name} should parse/lower before semantic rejection: {errors:#?}")
        });
        let errors =
            check_module(&semantic).expect_err("negative ownership fixture must be rejected");
        assert!(
            errors.iter().any(|error| error.code == expected_code),
            "{name} should emit {expected_code}; got {errors:#?}"
        );
    }
}
