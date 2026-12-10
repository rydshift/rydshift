//! Covers: fixtures_islands::island_built.
//! Values of a type that stays in the island, built by generic code, which cannot run in the
//! island: each value is built there by a constructor of its variant, which takes the fields
//! in the order they are written and gives the value's handle, and the generic code stays
//! translated around it.

use std::fmt::Display;
use std::ptr::NonNull;

/// A failure, one variant of which holds a `NonNull`: its values stay in the island.
pub enum Failure {
    Message(String),
    Coded { code: u32, detail: String },
    Missing,
    At(NonNull<u8>),
}

impl Failure {
    /// Generic, so it cannot be an island function: it builds its value through the island's
    /// constructor of the variant.
    pub fn message(text: impl Into<String>) -> Failure {
        Failure::Message(text.into())
    }

    /// Writes its fields in another order than the variant declares them, which is the order
    /// they are evaluated in.
    pub fn coded<Detail: Display>(detail: Detail, code: u32) -> Failure {
        Failure::Coded {
            detail: {
                println!("detail first");
                detail.to_string()
            },
            code: {
                println!("code second");
                code
            },
        }
    }

    /// A variant of no fields, for anything at all.
    pub fn missing<Anything>(_: Anything) -> Failure {
        Failure::Missing
    }

    /// Reads the value, in the island.
    pub fn describe(&self) -> String {
        match self {
            Failure::Message(text) => format!("message: {text}"),
            Failure::Coded { code, detail } => format!("code {code}: {detail}"),
            Failure::Missing => String::from("missing"),
            Failure::At(place) => format!("at dangling {}", *place == NonNull::dangling()),
        }
    }
}

/// Generic code of the crate that builds failures through what builds them.
fn first_failure<Text: Into<String> + Clone>(texts: &[Text]) -> Failure {
    match texts.first() {
        Some(text) => Failure::message(text.clone()),
        None => Failure::missing(texts.len()),
    }
}

pub fn main() {
    println!("{}", Failure::message("plain").describe());
    println!("{}", Failure::message(String::from("owned")).describe());
    println!("{}", Failure::coded(1.5, 404).describe());
    println!("{}", Failure::missing([1, 2]).describe());
    println!("{}", first_failure(&["first", "second"]).describe());
    println!("{}", first_failure::<String>(&[]).describe());
    println!("{}", Failure::At(NonNull::dangling()).describe());
}
