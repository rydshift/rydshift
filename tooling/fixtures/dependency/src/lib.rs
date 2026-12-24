//! A library between the dependent fixtures and the base they both use: it implements the base's
//! trait for a type of its own and hands the base's values on, and re-exports some of the base's
//! items under its own paths. A derive it uses runs on the host, and what it writes is translated
//! with the crate. It also reaches a standard process operation, directly and through another
//! item, so a supported operation is retained rather than deferred as a dependency failure.

use fixtures_dependency_base::{Describe, GREETING, Loud};

pub mod boxed;
pub mod planned;
pub mod references;
pub mod relays;
pub mod unasked;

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

/// The identity of a generic pair whose second element is a trait object, rebuilt exactly by callers.
pub fn callback_pair_identity<T: 'static>() -> std::any::TypeId {
    std::any::TypeId::of::<(T, Box<dyn Fn() -> u8>)>()
}

/// The identity of a generic pair with a higher-ranked callback trait object.
pub fn borrowed_callback_pair_identity<T: 'static>() -> std::any::TypeId {
    std::any::TypeId::of::<(T, Box<dyn for<'value> Fn(&'value u8) -> u8>)>()
}

/// The identity of a generic pair containing a function pointer.
pub fn function_pair_identity<T: 'static>() -> std::any::TypeId {
    std::any::TypeId::of::<(T, fn(u8) -> u8)>()
}

/// The identity of a generic pair containing this function's anonymous closure type.
pub fn closure_pair_identity<T: 'static>() -> std::any::TypeId {
    fn with_closure<T: 'static, C: 'static>(_: &C) -> std::any::TypeId {
        std::any::TypeId::of::<(T, C)>()
    }

    let closure = || 1_u8;
    with_closure::<T, _>(&closure)
}

/// The identity of a generic pair containing the coroutine type declared by this function.
pub fn coroutine_pair_identity<T: 'static>() -> std::any::TypeId {
    fn with_future<T: 'static, F: 'static>(_: &F) -> std::any::TypeId {
        std::any::TypeId::of::<(T, F)>()
    }

    let future = async { 1_u8 };
    with_future::<T, _>(&future)
}

/// A counter, whose type its callers name only as what it implements.
fn counting() -> impl Fn() -> u8 {
    || 2
}

/// The identity of a generic pair containing the type `counting`'s `impl Fn` stands for.
pub fn opaque_pair_identity<T: 'static>() -> std::any::TypeId {
    fn with_value<T: 'static, V: 'static>(_: &V) -> std::any::TypeId {
        std::any::TypeId::of::<(T, V)>()
    }

    let counter = counting();
    with_value::<T, _>(&counter)
}

/// Described by what the derive wrote.
#[derive(fixtures_dependency_derive::Describe)]
pub struct Tagged;

/// What a dependent hands its variants' constructors as functions.
#[derive(Debug)]
pub enum Reading {
    Celsius(i16),
    Missing,
}

/// A value of this crate behind the base's trait.
pub fn boxed_named(name: &str) -> Box<dyn Describe> {
    Box::new(Named {
        name: name.to_owned(),
    })
}

pub fn base_greeting() -> String {
    format!("{GREETING} from the middle")
}

/// Named as the module's first impl is in generated code, which yields the name to it.
pub fn impl0() -> &'static str {
    "the dependency's own impl0"
}

/// Whether direct and reified standard calls observe the same nonzero process identity.
pub fn process_ids_agree() -> bool {
    let direct = std::process::id();
    let process_id = std::process::id;
    let indirect = process_id();
    direct != 0 && indirect != 0 && direct == indirect
}

/// Reaches the standard operation through another item of this dependency.
pub fn indirect_process_ids_agree() -> bool {
    process_ids_agree()
}

/// Holds a type private to this crate, as serde_json's `Error` holds its `ErrorImpl`, which the
/// glue of a dependent's type holding a `Report` names.
pub struct Report {
    inner: Box<ReportInner>,
}

struct ReportInner {
    message: String,
}

impl Drop for ReportInner {
    fn drop(&mut self) {
        println!("drop report {}", self.message);
    }
}

impl Report {
    pub fn new(message: &str) -> Report {
        Report {
            inner: Box::new(ReportInner {
                message: message.to_owned(),
            }),
        }
    }

    pub fn message(&self) -> &str {
        &self.inner.message
    }

    /// The message shouted, which no dependent asks for: a worker loads what registers a
    /// function made a value, and nothing is generated of this one's module.
    pub fn shouted(&self) -> Option<String> {
        self.message().lines().map(unasked::shout).next()
    }
}
