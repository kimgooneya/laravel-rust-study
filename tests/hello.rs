use laravel::testing::prelude::*;

#[laravel::test]
async fn the_hello_page_greets_with_a_default_name(app: Application) {
    app.get("/hello")
        .await
        .assert_ok()
        .assert_view_is("hello")
        .assert_view_has("name", "Laravel Rust")
        .assert_see("안녕하세요, Laravel Rust!");
}

#[laravel::test]
async fn the_hello_page_greets_the_name_in_the_uri(app: Application) {
    app.get("/hello/Gooni")
        .await
        .assert_ok()
        .assert_view_has("name", "Gooni")
        .assert_see("안녕하세요, Gooni!");
}
