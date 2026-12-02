//! Covers: fixtures::proc_macro_outside.
//! `proc_macro` outside a procedural macro, as proc-macro2 reaches it from an ordinary program:
//! the compiler's bridge is never there, so a stream is only ever empty, `Delimiter` and `Spacing`
//! are plain enums, and every constructor of a span or a token panics, a punctuation of a letter
//! and a float that is not finite before the bridge is asked. A stream's `FromIterator` and
//! `Extend` still drive what they are handed, asking its hint where a `#[track_caller]` hint sees
//! it, and refuse a hint no buffer holds.

use std::fmt::Debug;
use std::marker::PhantomData;
use std::panic::Location;
use std::str::FromStr;

use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

/// Yields `left` empty streams, saying where its hint is asked and when it is stepped.
struct Told {
    left: u32,
}

impl Iterator for Told {
    type Item = TokenStream;

    fn next(&mut self) -> Option<TokenStream> {
        println!("next, {} left", self.left);
        let more = self.left.checked_sub(1)?;
        self.left = more;
        Some(TokenStream::new())
    }

    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        println!("size_hint from {}", Location::caller());
        let left = usize::try_from(self.left).unwrap_or(usize::MAX);
        (left, Some(left))
    }
}

/// Yields nothing, but says it will yield `lower` at least.
struct Hinted<T> {
    lower: usize,
    items: PhantomData<T>,
}

impl<T> Iterator for Hinted<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.lower, None)
    }
}

fn shown<T: Debug>(value: &T) {
    println!("shown {value:?}");
}

fn streams() {
    let stream = TokenStream::new();
    println!(
        "empty {}: {:?} [{}] [{:>4}] {:#?}",
        stream.is_empty(),
        stream,
        stream,
        stream,
        stream
    );
    println!("default {:?}", TokenStream::default());
    let cloned = stream.clone();
    println!("{} trees", cloned.into_iter().count());
    match stream.expand_expr() {
        Ok(expanded) => println!("expanded to {expanded}"),
        Err(error) => println!("{error:?}: {error} [{error:>30}]"),
    }
    shown(&stream);
}

fn iterated() {
    let collected: TokenStream = Told { left: 2 }.collect();
    println!("collected {collected:?}");
    let mut extended = TokenStream::new();
    extended.extend(Told { left: 1 });
    extended.extend(Vec::<TokenTree>::new());
    extended.extend(std::iter::empty::<Group>());
    extended.extend(Hinted::<Literal> {
        lower: 3,
        items: PhantomData,
    });
    let from_trees: TokenStream = Vec::<TokenTree>::new().into_iter().collect();
    let from_streams = TokenStream::from_iter(vec![TokenStream::new(), TokenStream::new()]);
    println!("{extended:?} {from_trees:?} {from_streams:?}");
}

fn enums() {
    let delimiters = [
        Delimiter::Parenthesis,
        Delimiter::Brace,
        Delimiter::Bracket,
        Delimiter::None,
    ];
    for delimiter in delimiters {
        println!(
            "{delimiter:?} [{delimiter:>12?}] {}",
            delimiter == Delimiter::Brace
        );
    }
    let spacing = Spacing::Joint;
    println!("{spacing:?} {}", spacing == Spacing::Alone);
    let named = match spacing {
        Spacing::Joint => "joint",
        Spacing::Alone => "alone",
    };
    println!("{named}");
    shown(&Delimiter::Bracket);
    shown(&Some(Spacing::Alone));
}

fn unmade() {
    let trees: Vec<TokenTree> = Vec::new();
    println!("{} trees, room for {}", trees.len(), trees.capacity());
    let span: Option<Span> = None;
    println!("no span: {}", span.is_none());
    println!("available: {}", proc_macro::is_available());
    if proc_macro::is_available() {
        let ident = Ident::new("never", Span::call_site());
        shown(&ident);
    }
    match trees.first() {
        Some(TokenTree::Ident(ident)) => println!("first {ident}"),
        Some(_) => println!("a first tree"),
        None => println!("no first tree"),
    }
    println!("{:?} kinds", kinds(TokenStream::new()));
}

/// The kind of each tree of `stream`: an arm for each kind of token, none of them ever taken.
fn kinds(stream: TokenStream) -> Vec<&'static str> {
    stream
        .into_iter()
        .map(|tree| match tree {
            TokenTree::Group(_) => "group",
            TokenTree::Punct(punct) if punct.as_char() == '+' => "plus",
            TokenTree::Punct(_) | TokenTree::Ident(_) => "word",
            TokenTree::Literal(_) => "literal",
        })
        .collect()
}

pub fn main() {
    streams();
    iterated();
    enums();
    unmade();
}

pub fn panic_case_span_outside_a_macro() {
    let span = Span::call_site();
    println!("{span:?}");
}

pub fn panic_case_parse_a_stream() {
    let parsed = TokenStream::from_str("a + b");
    println!("{}", parsed.is_ok());
}

pub fn panic_case_parse_a_literal() {
    let parsed: Result<Literal, _> = "7u8".parse();
    println!("{}", parsed.is_ok());
}

pub fn panic_case_punctuation_of_a_letter() {
    let punct = Punct::new('a', Spacing::Alone);
    println!("{punct}");
}

pub fn panic_case_punctuation_outside_a_macro() {
    let punct = Punct::new('+', Spacing::Joint);
    println!("{punct}");
}

pub fn panic_case_infinite_literal() {
    let literal = Literal::f64_suffixed(f64::NEG_INFINITY);
    println!("{literal}");
}

pub fn panic_case_nan_literal() {
    let literal = Literal::f32_unsuffixed(f32::NAN);
    println!("{literal}");
}

pub fn panic_case_float_literal_outside_a_macro() {
    let literal = Literal::f32_suffixed(1.5);
    println!("{literal}");
}

pub fn panic_case_integer_literal_outside_a_macro() {
    let literal = Literal::u8_suffixed(7);
    println!("{literal}");
}

pub fn panic_case_string_literal_outside_a_macro() {
    let literal = Literal::string("text");
    println!("{literal}");
}

pub fn panic_case_group_outside_a_macro() {
    let group = Group::new(Delimiter::Brace, TokenStream::new());
    println!("{group}");
}

pub fn panic_case_tree_of_a_group_outside_a_macro() {
    let tree = TokenTree::Group(Group::new(Delimiter::Parenthesis, TokenStream::new()));
    println!("{tree}");
}

pub fn panic_case_hint_no_buffer_holds() {
    let mut stream = TokenStream::new();
    stream.extend(Hinted::<TokenTree> {
        lower: usize::MAX,
        items: PhantomData,
    });
    println!("{stream:?}");
}
