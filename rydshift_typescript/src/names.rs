//! Output names: case conversion plus collision avoidance.
//!
//! Every binding is handed out by a `NameScope`, which gives a taken name a number. A name the
//! compiler makes up by position (`dictionary0`, `argument1`) needs no scope: a scope hands
//! that shape to nothing else.

use std::rc::Rc;

use convert_case::{Case, Casing};
use rustc_hash::{FxHashMap, FxHashSet};

/// Words that cannot be bound as identifiers in a TS module, the globals generated code relies
/// on, which a binding must not shadow, and `then`, which a module must not export: a namespace
/// that has it is a thenable, which `await import(..)` calls and never sees settle.
pub fn is_reserved(name: &str) -> bool {
    matches!(
        name,
        "then"
            | "arguments"
            | "await"
            | "break"
            | "case"
            | "catch"
            | "class"
            | "const"
            | "continue"
            | "debugger"
            | "default"
            | "delete"
            | "do"
            | "else"
            | "enum"
            | "eval"
            | "export"
            | "extends"
            | "false"
            | "finally"
            | "for"
            | "function"
            | "if"
            | "implements"
            | "import"
            | "in"
            | "instanceof"
            | "interface"
            | "let"
            | "new"
            | "null"
            | "package"
            | "private"
            | "protected"
            | "public"
            | "return"
            | "static"
            | "super"
            | "switch"
            | "this"
            | "throw"
            | "true"
            | "try"
            | "typeof"
            | "var"
            | "void"
            | "while"
            | "with"
            | "yield"
            | "undefined"
            | "NaN"
            | "Infinity"
            | "globalThis"
            | "Object"
            | "Array"
            | "Number"
            | "BigInt"
            | "String"
            | "Boolean"
            | "Symbol"
            | "Math"
            | "Error"
            | "Map"
            | "Set"
            | "JSON"
            | "Promise"
            | "Reflect"
            | "Iterator"
            | "URL"
            | "Worker"
            | "any"
            | "unknown"
            | "never"
            | "object"
            | "number"
            | "string"
            | "boolean"
            | "bigint"
            | "symbol"
    )
}

/// What the compiler names by position: the kind of thing and its index among its kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Positional {
    /// The record of a trait bound a generic function is handed.
    Dictionary,
    /// The record of a supertrait an implementation's record is built from.
    Supertrait,
    /// A parameter of a function the compiler writes around a constructor.
    Argument,
    /// The function that drops the values of one type.
    DropGlue,
    /// The drop glue of a type parameter, which a generic item is handed.
    Drop,
    /// A layout a generic item is handed, by its position among what the item needs.
    Layout,
    /// The codec of a type a generic item is handed for the messages of a worker it spawns.
    Codec,
    /// A layout each call of a trait's method hands what meets it, by its position among what
    /// the method requires.
    Required,
    /// A codec each call of a trait's method hands what meets it, which a record's member takes
    /// beside the codecs its record is built with.
    RequiredCodec,
    /// The location a `#[track_caller]` function or closure is handed for its caller.
    Caller,
    /// A module's constant of a panic location it hands.
    PanicSite,
    /// A module's constant of a standard-library panic site it hands, which the program places.
    StdSite,
    /// A type parameter standing for an associated type that is not known.
    Associated,
    /// A type parameter standing for the associated types of the associated types a bound's
    /// trait declares bounded by traits with associated types of their own.
    Nested,
    /// A type parameter Rust gives no usable name.
    Parameter,
    /// A module's codec of a struct or an enum that crosses to its island.
    IslandCodec,
    /// A constant a type's drop glue is handed, by its position among them.
    Constant,
}

impl Positional {
    const ALL: [Self; 17] = [
        Self::Dictionary,
        Self::Supertrait,
        Self::Argument,
        Self::DropGlue,
        Self::Drop,
        Self::Layout,
        Self::Codec,
        Self::Required,
        Self::RequiredCodec,
        Self::Caller,
        Self::PanicSite,
        Self::StdSite,
        Self::Associated,
        Self::Nested,
        Self::Parameter,
        Self::IslandCodec,
        Self::Constant,
    ];

    const fn prefix(self) -> &'static str {
        match self {
            Self::Dictionary => "dictionary",
            Self::Supertrait => "supertrait",
            Self::Argument => "argument",
            Self::DropGlue => "dropGlue",
            Self::Drop => "drop",
            Self::Layout => "layout",
            Self::Codec => "codec",
            Self::Required => "required",
            Self::RequiredCodec => "requiredCodec",
            Self::Caller => "caller",
            Self::PanicSite => "panicSite",
            Self::StdSite => "stdSite",
            Self::Associated => "Associated",
            Self::Nested => "Nested",
            Self::Parameter => "Parameter",
            Self::IslandCodec => "islandCodec",
            Self::Constant => "const",
        }
    }

    pub fn name(self, index: impl std::fmt::Display) -> String {
        format!("{}{index}", self.prefix())
    }
}

/// Whether `name` has the shape of a positional name: one of the prefixes and then digits.
pub fn is_positional(name: &str) -> bool {
    if !name.as_bytes().last().is_some_and(u8::is_ascii_digit) {
        return false;
    }
    Positional::ALL.iter().any(|kind| {
        name.strip_prefix(kind.prefix()).is_some_and(|digits| {
            !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
        })
    })
}

/// The names the functions the compiler writes of a value give the value and each element of it.
pub const VALUE: &str = "value";
pub const ELEMENT: &str = "element";

/// Whether `name` is one a const parameter is not handed under: reserved, positional, or what a
/// function the compiler writes names the value beside it.
pub fn is_constant_taken(name: &str) -> bool {
    is_reserved(name) || is_positional(name) || name == VALUE || name == ELEMENT
}

/// Whether appending digits to `base` would produce a positional name (zero-allocation equivalent
/// of `is_positional(&format!("{base}0"))`).
fn is_positional_prefix(base: &str) -> bool {
    Positional::ALL.iter().any(|kind| {
        base.strip_prefix(kind.prefix())
            .is_some_and(|rest| rest.bytes().all(|byte| byte.is_ascii_digit()))
    })
}

/// camelCase for values (functions, locals, fields, methods), keeping leading underscores.
pub fn value_case(rust_name: &str) -> String {
    let trimmed = rust_name.trim_start_matches('_');
    let prefix = rust_name.strip_suffix(trimmed).unwrap_or_default();
    if trimmed.is_empty() {
        return rust_name.to_string();
    }
    if trimmed.chars().all(|character| {
        character.is_ascii_uppercase() || character.is_ascii_digit() || character == '_'
    }) {
        // SCREAMING_CASE constants keep their spelling.
        return rust_name.to_string();
    }
    format!("{prefix}{}", trimmed.to_case(Case::Camel))
}

/// A set of names already bound in one scope, handing out fresh names on request. Supports an
/// immutable `parent` layer so function scopes share the module/runtime names without cloning them.
#[derive(Default, Clone)]
pub struct NameScope {
    parent: Option<Rc<NameScope>>,
    used: FxHashSet<String>,
    /// For each name numbered, the number its next holder tries first: every number below it is
    /// taken, as no name is ever freed, so a run of temporaries does not search from two again.
    next: FxHashMap<String, usize>,
}

impl NameScope {
    /// Creates an empty child scope layered over `parent` in O(1).
    pub fn child(parent: Rc<NameScope>) -> Self {
        Self {
            parent: Some(parent),
            used: FxHashSet::default(),
            next: FxHashMap::default(),
        }
    }

    fn next_counter(&self, base: &str) -> Option<usize> {
        self.next.get(base).copied().or_else(|| {
            self.parent
                .as_ref()
                .and_then(|parent| parent.next_counter(base))
        })
    }

    /// Binds `wanted` or the first free `wantedN`, and returns the bound name. A word the
    /// language keeps, and a name of the shape the compiler keeps, take an underscore first.
    pub fn fresh(&mut self, wanted: &str) -> String {
        let base = if is_reserved(wanted) || wanted.is_empty() || is_positional(wanted) {
            format!("{wanted}_")
        } else {
            wanted.to_string()
        };
        if !self.contains(&base) {
            self.used.insert(base.clone());
            return base;
        }
        // A number is set off from a name that ends in one, and from a name that would take
        // the compiler's shape with any number after it.
        let separator =
            if base.ends_with(|last: char| last.is_ascii_digit()) || is_positional_prefix(&base) {
                "_"
            } else {
                ""
            };
        let mut counter = self.next_counter(&base).unwrap_or(2);
        loop {
            let candidate = format!("{base}{separator}{counter}");
            // The names taken are finitely many, so going round finds a free one.
            let following = counter.wrapping_add(1);
            if !self.contains(&candidate) {
                self.used.insert(candidate.clone());
                self.next.insert(base, following);
                return candidate;
            }
            counter = following;
        }
    }

    /// Takes `name` for something that is not renamed, and says whether it was free.
    pub fn reserve(&mut self, name: &str) -> bool {
        if self.contains(name) {
            return false;
        }
        self.used.insert(name.to_string())
    }

    pub fn contains(&self, name: &str) -> bool {
        self.used.contains(name)
            || self
                .parent
                .as_ref()
                .is_some_and(|parent| parent.contains(name))
    }
}

#[cfg(test)]
mod tests {
    use super::{NameScope, Positional, is_positional};

    #[test]
    fn a_taken_name_gets_a_number() {
        let mut scope = NameScope::default();
        assert_eq!(scope.fresh("value"), "value");
        assert_eq!(scope.fresh("value"), "value2");
        assert_eq!(scope.fresh("value"), "value3");
    }

    #[test]
    fn a_number_is_set_off_from_a_name_that_ends_in_one() {
        let mut scope = NameScope::default();
        assert_eq!(scope.fresh("__self0"), "__self0");
        assert_eq!(scope.fresh("__self0"), "__self0_2");
    }

    #[test]
    fn a_reserved_word_takes_an_underscore() {
        let mut scope = NameScope::default();
        assert_eq!(scope.fresh("try"), "try_");
        assert_eq!(scope.fresh("try"), "try_2");
        assert_eq!(scope.fresh(""), "_");
    }

    #[test]
    fn nothing_is_given_a_positional_shape() {
        let mut scope = NameScope::default();
        assert_eq!(scope.fresh("dictionary0"), "dictionary0_");
        // The prefix alone is an ordinary name, and its second holder is not `argument2`.
        assert_eq!(scope.fresh("argument"), "argument");
        assert_eq!(scope.fresh("argument"), "argument_2");
        assert_eq!(scope.fresh("argument"), "argument_3");
        assert!(is_positional(&Positional::Argument.name(2)));
        assert!(!is_positional("argument"));
        assert!(!is_positional("argument_2"));
        assert!(!is_positional("arguments12"));
    }

    #[test]
    fn a_numbered_name_taken_meanwhile_is_passed_over() {
        let mut scope = NameScope::default();
        assert_eq!(scope.fresh("value"), "value");
        assert_eq!(scope.fresh("value"), "value2");
        assert!(scope.reserve("value3"));
        assert!(scope.reserve("value5"));
        assert_eq!(scope.fresh("value"), "value4");
        assert_eq!(scope.fresh("value"), "value6");
        let copied = scope.clone();
        assert_eq!(scope.fresh("value"), "value7");
        assert!(!copied.contains("value7"));
    }

    #[test]
    fn a_reserved_name_is_not_handed_out_again() {
        let mut scope = NameScope::default();
        assert!(scope.reserve("ok"));
        assert!(!scope.reserve("ok"));
        assert_eq!(scope.fresh("ok"), "ok2");
    }
}
