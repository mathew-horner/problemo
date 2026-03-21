use problemo_derive::Problem;

#[derive(Problem)]
enum TypeDuped {
    #[problem(type_ = "KIND", type_ = "kind")]
    Kind,
}

#[derive(Problem)]
enum StatusDuped {
    #[problem(status = 200, status = 400)]
    Kind,
}

#[derive(Problem)]
enum TitleDuped {
    #[problem(title = "Kind Error", title = "Error Kind")]
    Kind,
}

#[derive(Problem)]
enum DetailDuped {
    #[problem(detail = "the details", detail = "other details")]
    Kind,
}

#[derive(Problem)]
enum InstanceDuped {
    #[problem(instance = "1", instance = "2")]
    Kind,
}

fn main() {}
