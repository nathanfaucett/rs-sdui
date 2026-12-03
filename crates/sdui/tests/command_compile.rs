#[cfg(feature = "function")]
#[test]
fn invalid_command_definitions_and_calls_fail_at_compile_time() {
    let tests = trybuild::TestCases::new();
    tests.compile_fail("tests/compile/command/*.rs");
}
