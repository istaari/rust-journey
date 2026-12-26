/// Build a `Vec<Header<'_>>` from `"Name" => "Value"` pairs.
#[macro_export]
macro_rules! headers {
    ($($name:expr => $value:expr),* $(,)?) => {{
        // TODO: expand into Vec<Header<'_>>
        let _ = ($(&$name, &$value,)*);
        ::std::vec::Vec::<$crate::Header<'_>>::new()
    }};
}

/// Build a `Response` from a status code, optional headers, and body.
#[macro_export]
macro_rules! response {
    ($status:expr, $body:expr) => {{
        // TODO: construct Response with status, optional headers, and body
        $crate::Response::new($status, $body)
    }};
}
