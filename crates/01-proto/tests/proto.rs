use proxy_proto::{Method, Request, Response, StatusCode, Version, headers, response};

#[test]
#[ignore = "unignore after implementing proxy-proto"]
fn parse_get_request_and_lookup_header() {
    let raw = b"GET /health HTTP/1.1\r\nHost: localhost\r\nX-Trace-Id: abc\r\n\r\n";
    let req = Request::parse(raw).expect("valid request");
    assert_eq!(req.method, Method::Get);
    assert_eq!(req.target, "/health");
    assert_eq!(req.version, Version::Http11);
    assert_eq!(req.header("host"), Some("localhost"));
    assert_eq!(req.header("x-trace-id"), Some("abc"));
}

#[test]
#[ignore = "unignore after implementing proxy-proto"]
fn response_round_trip() {
    let resp =
        Response::new(StatusCode::OK, b"ok".to_vec()).with_header("Content-Type", "text/plain");
    let wire = resp.to_bytes();
    let parsed = Response::parse(&wire).expect("valid response");
    assert_eq!(parsed.status, StatusCode::OK);
    assert_eq!(parsed.body, b"ok");
}

#[test]
#[ignore = "unignore after implementing proxy-proto macros"]
fn declarative_macros_construct_types() {
    let hdrs = headers!("Content-Type" => "text/plain", "X-Test" => "1");
    assert_eq!(hdrs.len(), 2);

    let resp = response!(StatusCode::OK, b"hello".to_vec());
    assert_eq!(resp.status, StatusCode::OK);
}
