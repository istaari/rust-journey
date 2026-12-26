#[proxy_macros::route(GET "/users/:id")]
#[allow(dead_code)]
fn get_user() -> &'static str {
    "user"
}

#[derive(proxy_macros::IntoResponse)]
#[allow(dead_code)]
struct ApiMessage {
    body: String,
}

#[test]
#[ignore = "unignore after implementing proxy-macros"]
fn macro_smoke_test() {
    let pattern = proxy_macros::path_pattern!("/api/:id");
    assert_eq!(pattern, "/api/:id");
    assert_eq!(get_user(), "user");
}
