use problemo::Problem;
use problemo_derive::Problem;

#[test]
fn named_in_type_() {
    #[derive(Problem)]
    enum Error {
        #[problem(type_ = "{value}")]
        Kind { value: &'static str },
    }
    assert_eq!(Problem::from(Error::Kind { value: "some value" }).type_, Some("some value".into()));
}

#[test]
fn named_in_title() {
    #[derive(Problem)]
    enum Error {
        #[problem(title = "{value}")]
        Kind { value: &'static str },
    }
    assert_eq!(Problem::from(Error::Kind { value: "some value" }).title, Some("some value".into()));
}

#[test]
fn named_in_detail() {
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
fn named_in_instance() {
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

#[test]
fn unnamed_in_type_() {
    #[derive(Problem)]
    enum Error {
        #[problem(type_ = "{0}")]
        Kind(&'static str),
    }
    assert_eq!(Problem::from(Error::Kind("some value")).type_, Some("some value".into()));
}

#[test]
fn unnamed_in_title() {
    #[derive(Problem)]
    enum Error {
        #[problem(title = "{0}")]
        Kind(&'static str),
    }
    assert_eq!(Problem::from(Error::Kind("some value")).title, Some("some value".into()));
}

#[test]
fn unnamed_in_detail() {
    #[derive(Problem)]
    enum Error {
        #[problem(detail = "{0}")]
        Kind(&'static str),
    }
    assert_eq!(Problem::from(Error::Kind("some value")).detail, Some("some value".into()));
}

#[test]
fn unnamed_in_instance() {
    #[derive(Problem)]
    enum Error {
        #[problem(instance = "{0}")]
        Kind(&'static str),
    }
    assert_eq!(Problem::from(Error::Kind("some value")).instance, Some("some value".into()));
}
