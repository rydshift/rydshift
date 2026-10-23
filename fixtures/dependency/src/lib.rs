//! A library between the dependent fixtures and the base they both use: it implements the base's
//! trait for a type of its own and hands the base's values on, and re-exports some of the base's
//! items under its own paths. A derive it uses runs on the host, and what it writes is translated
//! with the crate.

use fixtures_dependency_base::{Describe, GREETING, Loud};

pub use fixtures_dependency_base::Counter as BaseCounter;
pub use fixtures_dependency_base::shapes;

pub struct Named {
    pub name: String,
}

impl Describe for Named {
    fn describe(&self) -> String {
        format!("named {}", self.name)
    }
}

/// What each of `items` says it is, through the base's trait.
pub fn describe_all<T: Describe>(items: &[T]) -> Vec<String> {
    items.iter().map(|item| item.describe()).collect()
}

pub fn loud_pair(left: u8, right: u8) -> (Loud, Loud) {
    (Loud(left), Loud(right))
}

/// Described by what the derive wrote.
#[derive(fixtures_dependency_derive::Describe)]
pub struct Tagged;

/// A value of this crate behind the base's trait.
pub fn boxed_named(name: &str) -> Box<dyn Describe> {
    Box::new(Named {
        name: name.to_owned(),
    })
}

/// An enum whose values carry their variant under `kind`, decided where it is declared: a crate
/// that builds or matches one reads it there too.
#[cfg_attr(rydshift, rydshift::translate(tag = "kind"))]
pub enum Event {
    Opened { by: String },
    Closed(u32),
}

pub fn opened(by: &str) -> Event {
    Event::Opened { by: by.to_owned() }
}

pub fn base_greeting() -> String {
    format!("{GREETING} from the middle")
}
