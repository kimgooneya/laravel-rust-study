use laravel::prelude::*;
use laravel::view::View;

pub async fn index() -> View {
    greeting("Laravel Rust")
}

pub async fn show(Params(name): Params<String>) -> View {
    greeting(&name)
}

fn greeting(name: &str) -> View {
    let topics = ["라우트", "핸들러", "뷰"];

    view("hello", data! { name, topics })
}
