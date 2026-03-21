// TODO: Why does the compiler think value is unused?
#![expect(unused)]

use problemo::Problem;
use problemo_derive::Problem;

#[test]
fn in_type_() {
    #[derive(Problem)]
    enum Error {
        #[problem(type_ = "{value}")]
        Kind { value: &'static str },
    }
    assert_eq!(Problem::from(Error::Kind { value: "some value" }).type_, Some("some value".into()));
}

#[test]
fn in_title() {
    #[derive(Problem)]
    enum Error {
        #[problem(title = "{value}")]
        Kind { value: &'static str },
    }
    assert_eq!(Problem::from(Error::Kind { value: "some value" }).title, Some("some value".into()));
}

#[test]
fn in_detail() {
    #[derive(Problem)]
    enum Error {
        #[problem(detail = "{value}")]
        Kind { value: &'static str },
    }
    assert_eq!(
        Problem::from(Error::Kind { value: "some value" }).detail,
        Some("some value".into())
    );
}

#[test]
fn in_instance() {
    #[derive(Problem)]
    enum Error {
        #[problem(instance = "{value}")]
        Kind { value: &'static str },
    }
    assert_eq!(
        Problem::from(Error::Kind { value: "some value" }).instance,
        Some("some value".into())
    );
}
