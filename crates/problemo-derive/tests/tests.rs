use trybuild::TestCases;

#[test]
fn compile_fail() {
    TestCases::new().compile_fail("tests/compile-fail/*.rs");
}
