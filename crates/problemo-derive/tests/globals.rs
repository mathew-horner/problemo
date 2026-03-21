use problemo::Problem;
use problemo_derive::Problem;

#[test]
fn in_type_() {
    #[derive(Problem)]
    enum Error {
        #[problem(type_ = "{{TYPE_GLOBAL}}/{{NOT_GLOBAL}}/problems/kind")]
        Kind,
    }

    problemo::register_global("TYPE_GLOBAL", "https://example.com");
    assert_eq!(
        Problem::from(Error::Kind).type_,
        Some("https://example.com/{NOT_GLOBAL}/problems/kind".into())
    );
}

#[test]
fn in_title() {
    #[derive(Problem)]
    enum Error {
        #[problem(title = "{{TITLE_GLOBAL}} {{NOT_GLOBAL}}")]
        Kind,
    }

    problemo::register_global("TITLE_GLOBAL", "value");
    assert_eq!(Problem::from(Error::Kind).title, Some("value {NOT_GLOBAL}".into()));
}

#[test]
fn in_detail() {
    #[derive(Problem)]
    enum Error {
        #[problem(detail = "{{DETAIL_GLOBAL}} {{NOT_GLOBAL}}")]
        Kind,
    }

    problemo::register_global("DETAIL_GLOBAL", "value");
    assert_eq!(Problem::from(Error::Kind).detail, Some("value {NOT_GLOBAL}".into()));
}

#[test]
fn in_instance() {
    #[derive(Problem)]
    enum Error {
        #[problem(instance = "{{INSTANCE_GLOBAL}}/{{NOT_GLOBAL}}/endpoint")]
        Kind,
    }

    problemo::register_global("INSTANCE_GLOBAL", "https://example.com");
    assert_eq!(
        Problem::from(Error::Kind).instance,
        Some("https://example.com/{NOT_GLOBAL}/endpoint".into())
    );
}
