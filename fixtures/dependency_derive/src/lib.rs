//! A derive a dependent uses. The build compiles it for the host and runs it as it is: only the
//! code it writes into the dependent is translated.

use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

/// Implements `fixtures_dependency_base::Describe` for a struct or an enum, describing a value
/// by the name of its type.
#[proc_macro_derive(Describe)]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    let Some(name) = type_name(input) else {
        return compile_error("`Describe` is derived for a struct or an enum");
    };
    let implementation = format!(
        "impl ::fixtures_dependency_base::Describe for {name} {{ \
            fn describe(&self) -> ::std::string::String {{ \
                ::std::string::String::from(\"derived {name}\") \
            }} \
        }}"
    );
    implementation
        .parse()
        .unwrap_or_else(|error| compile_error(&format!("`Describe` wrote no Rust: {error}")))
}

/// The name of the type `input` declares.
fn type_name(input: TokenStream) -> Option<Ident> {
    let mut tokens = input.into_iter();
    while let Some(token) = tokens.next() {
        if let TokenTree::Ident(keyword) = &token
            && matches!(keyword.to_string().as_str(), "struct" | "enum")
        {
            return match tokens.next() {
                Some(TokenTree::Ident(name)) => Some(name),
                _ => None,
            };
        }
    }
    None
}

/// `compile_error!(message)`, built token by token, so that writing it cannot fail.
fn compile_error(message: &str) -> TokenStream {
    let span = Span::call_site();
    TokenStream::from_iter([
        TokenTree::Ident(Ident::new("compile_error", span)),
        TokenTree::Punct(Punct::new('!', Spacing::Alone)),
        TokenTree::Group(Group::new(
            Delimiter::Parenthesis,
            TokenStream::from_iter([TokenTree::Literal(Literal::string(message))]),
        )),
    ])
}
