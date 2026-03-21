use problemo_derive::Problem;

#[derive(Problem)]
enum Error {
    #[problem(status = 99)]
    Kind,
}

fn main() {}
