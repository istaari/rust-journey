//! Procedural macros for routing, response derivation, and compile-time path patterns.

use proc_macro::TokenStream;

mod expand {
    use proc_macro2::TokenStream as TokenStream2;

    #[allow(dead_code)]
    pub fn expand_route(_attr: TokenStream2, _item: TokenStream2) -> syn::Result<TokenStream2> {
        // TODO: parse route attribute (method + path) and wrap handler metadata
        todo!("expand_route")
    }

    #[allow(dead_code)]
    pub fn expand_into_response(_input: TokenStream2) -> syn::Result<TokenStream2> {
        // TODO: generate IntoResponse impl for structs/enums
        todo!("expand_into_response")
    }

    #[allow(dead_code)]
    pub fn expand_path_pattern(_input: TokenStream2) -> syn::Result<TokenStream2> {
        // TODO: validate path pattern literal at compile time and emit matcher
        todo!("expand_path_pattern")
    }
}

/// Attribute macro for HTTP route handlers, e.g. `#[route(GET "/users/:id")]`.
#[proc_macro_attribute]
pub fn route(_attr: TokenStream, item: TokenStream) -> TokenStream {
    // TODO: delegate to `expand::expand_route`
    item
}

/// Derive macro for converting domain types into `proxy_proto::Response`.
#[proc_macro_derive(IntoResponse)]
pub fn derive_into_response(_input: TokenStream) -> TokenStream {
    // TODO: delegate to `expand::expand_into_response`
    TokenStream::new()
}

/// Function-like macro for compile-time route pattern validation.
#[proc_macro]
pub fn path_pattern(input: TokenStream) -> TokenStream {
    // TODO: delegate to `expand::expand_path_pattern`
    input
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::expand;

    #[test]
    #[ignore = "unignore after implementing expand_route"]
    fn expands_route_attribute() {
        let attr = quote!(GET "/users/:id");
        let item = quote!(
            fn get_user() {}
        );
        let out = expand::expand_route(attr, item).expect("valid route");
        assert!(!out.is_empty());
    }

    #[test]
    #[ignore = "unignore after implementing expand_into_response"]
    fn expands_into_response_derive() {
        let input = quote!(
            struct Health {
                ok: bool,
            }
        );
        let out = expand::expand_into_response(input).expect("valid derive");
        assert!(!out.is_empty());
    }

    #[test]
    #[ignore = "unignore after implementing expand_path_pattern"]
    fn expands_path_pattern_macro() {
        let input = quote!("/api/:id");
        let out = expand::expand_path_pattern(input).expect("valid pattern");
        assert!(!out.is_empty());
    }
}
