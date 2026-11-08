//! The decisions of how TypeScript is written, which the back end declares and the driver reads
//! from every scope beside its own, and what the back end reads them into once for a crate.

use std::collections::BTreeMap;

use rydshift_ir::decisions::{Chosen, Decisions};
use rydshift_ir::operator::Overflow;
use rydshift_ir::strategies;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::translation::{Bounds, Declared, Scope, Strategy};
use rydshift_ir::types::IntType;

/// The key `holding` is set by.
const HOLDING: &str = "holding";
/// The key `strings` is set by.
const STRINGS: &str = "strings";
/// The key `imports` is set by.
const IMPORTS: &str = "imports";
/// The key `runtime` is set by.
const RUNTIME: &str = "runtime";
/// The key `f32` is set by.
const SINGLE: &str = "f32";
/// The key `formatting` is set by.
const FORMATTING: &str = "formatting";

strategies! {
    /// How a program holds its integers. Every crate of a program holds them alike, and the
    /// runtime holds them as `Exact` does, so a standard function's own integers cross where the
    /// program holds them otherwise (`lowering.rs`).
    #[derive(Default)]
    pub IntegerHolding {
        /// Widths to 32 bits as numbers, `isize` and `usize` as numbers while safe and bigints
        /// otherwise, and 64- and 128-bit integers as bigints.
        #[default]
        Exact => "exact";
        /// `isize` and `usize` as bigints too, so every integer is exact.
        Bigint => "bigint";
        /// Every width as a number: a value past 2^53 is rounded. For code whose integers stay
        /// below it, with `integers = "unchecked"` where nothing overflows.
        Number => "number";
    }
}

impl IntegerHolding {
    /// Whether `int` is held otherwise than the runtime holds it, and so crosses at a call of a
    /// standard function whose own signature has it.
    pub const fn crosses(self, int: IntType) -> bool {
        match int {
            IntType::Isize | IntType::Usize => matches!(self, Self::Exact | Self::Bigint),
            IntType::I64 | IntType::U64 | IntType::I128 | IntType::U128 => {
                matches!(self, Self::Number)
            }
            IntType::I8
            | IntType::I16
            | IntType::I32
            | IntType::U8
            | IntType::U16
            | IntType::U32 => false,
        }
    }
}

strategies! {
    /// What text is measured in: UTF-8 bytes, as Rust measures it, or the UTF-16 code units a
    /// JavaScript string is made of. The runtime is the program's, so it measures alike for
    /// every crate.
    #[derive(Default)]
    pub Strings {
        #[default]
        Utf8 => "utf8";
        Utf16 => "utf16";
    }
}

strategies! {
    /// How a module of the output names a module it imports: by its `.ts` file, by the `.js`
    /// file it is compiled to, or by its path alone, which a bundler resolves.
    #[derive(Default)]
    pub Imports {
        #[default]
        Ts => "ts";
        Js => "js";
        None => "none";
    }
}

strategies! {
    /// How an `f32` is computed: rounded to an `f32` after each operation and cast, as Rust
    /// computes it, or not rounded, so that it holds the `f64` a JavaScript number computes.
    #[derive(Default)]
    pub Single {
        #[default]
        Exact => "exact";
        Double => "f64";
    }
}

strategies! {
    /// How `format_args!` is written: by the runtime, which implements Rust's format
    /// specification, or as one template literal made where the arguments are, with exact
    /// formatting for each placeholder the template cannot write itself.
    #[derive(Default)]
    pub Formatting {
        #[default]
        Exact => "exact";
        Template => "template";
    }
}

/// What the back end declares.
pub(crate) fn declared() -> Vec<Declared> {
    let program = Scope::Program { interface: false };
    let shared = Scope::Program { interface: true };
    vec![
        Declared::strategies(HOLDING, shared, Some(IntegerHolding::Exact)),
        Declared::strategies(STRINGS, program, Some(Strings::Utf8)),
        Declared::strategies(IMPORTS, program, Some(Imports::Ts)),
        Declared::text(RUNTIME, "a module specifier", shared),
        Declared::strategies(SINGLE, Scope::Narrowable, Some(Single::Exact)),
        Declared::strategies(FORMATTING, Scope::Narrowable, Some(Formatting::Exact)),
    ]
}

/// The strategy `key` is set to in `chosen`, or `S`'s default. The driver checked what each
/// scope set against what the back end declares, so anything else is a defect of one of them.
fn strategy<S: Strategy + Default>(chosen: &Chosen, key: &str) -> Result<S, String> {
    match chosen.get(key) {
        None => Ok(S::default()),
        Some(value) => S::parse(value).ok_or_else(|| {
            format!(
                "rydshift: the back end declares no `{value}` for `{key}`, which a scope set it to"
            )
        }),
    }
}

/// What every crate of the program decides alike.
pub(crate) struct TsProgram {
    pub(crate) integers: IntegerHolding,
    pub(crate) imports: Imports,
    /// What generated code imports the runtime by, where it is not `@rydshift/mirror`.
    pub(crate) runtime: Option<String>,
    pub(crate) strings: Strings,
    /// How a `String` is held: as text, or, where the program reads a string's capacity, as the
    /// runtime's `RustString`, which carries it.
    pub(crate) string_holding: StringHolding,
}

/// How a program holds a `String`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum StringHolding {
    /// A JS string, as a `&str` is.
    Text,
    /// A `RustString`: its text, its length and its capacity.
    Object,
}

impl TsProgram {
    pub(crate) fn of(program: &rydshift_ir::Program) -> Result<TsProgram, String> {
        Ok(TsProgram {
            integers: strategy(&program.chosen, HOLDING)?,
            imports: strategy(&program.chosen, IMPORTS)?,
            runtime: program.chosen.get(RUNTIME).map(str::to_owned),
            strings: strategy(&program.chosen, STRINGS)?,
            string_holding: match program.string_capacity {
                rydshift_ir::capacity::StringCapacity::Unobserved => StringHolding::Text,
                rydshift_ir::capacity::StringCapacity::Observed => StringHolding::Object,
            },
        })
    }
}

/// What one item is translated with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Decided {
    pub(crate) overflow: Overflow,
    pub(crate) bounds: Bounds,
    pub(crate) single: Single,
    pub(crate) formatting: Formatting,
}

impl Decided {
    fn of(decided: &rydshift_ir::decisions::Decided) -> Result<Decided, String> {
        Ok(Decided {
            overflow: decided.overflow,
            bounds: decided.bounds,
            single: strategy(&decided.chosen, SINGLE)?,
            formatting: strategy(&decided.chosen, FORMATTING)?,
        })
    }
}

/// What a crate's items are translated with.
pub(crate) struct ItemDecisions {
    crate_wide: Decided,
    items: BTreeMap<SymbolId, Decided>,
}

impl ItemDecisions {
    pub(crate) fn of(decisions: &Decisions) -> Result<ItemDecisions, String> {
        Ok(ItemDecisions {
            crate_wide: Decided::of(decisions.crate_wide())?,
            items: decisions
                .items()
                .map(|(symbol, decided)| Ok((symbol, Decided::of(decided)?)))
                .collect::<Result<_, String>>()?,
        })
    }

    /// What `item` is translated with, or what is outside any item.
    pub(crate) fn at(&self, item: Option<SymbolId>) -> Decided {
        item.and_then(|item| self.items.get(&item).copied())
            .unwrap_or(self.crate_wide)
    }
}

#[cfg(test)]
mod tests {
    use rydshift_ir::translation::Strategy;

    use super::{Formatting, Imports, IntegerHolding, Single, Strings};

    /// The default of each strategy is the first it names, which is what the back end declares
    /// as its default.
    #[test]
    fn each_default_is_declared() {
        assert_eq!(
            IntegerHolding::default().as_text(),
            IntegerHolding::named()[0]
        );
        assert_eq!(Strings::default().as_text(), Strings::named()[0]);
        assert_eq!(Imports::default().as_text(), Imports::named()[0]);
        assert_eq!(Single::default().as_text(), Single::named()[0]);
        assert_eq!(Formatting::default().as_text(), Formatting::named()[0]);
    }
}
