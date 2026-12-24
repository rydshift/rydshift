//! A function that is not translated, as the IR carries it: rustc compiles it for a target of
//! the back end's choosing, and generated code reaches it through an export.

use std::collections::BTreeSet;

use super::classification::crossing::LentValues;
use super::classification::proxies::{Answered, Handed, Receiver};
use crate::adt::Representation;
use crate::body::Body;
use crate::call::{CallItem, TypeIdentity};
use crate::expression::{Expression, ExpressionKind};
use crate::generics::GenericParamId;
use crate::item::{Code, Function, Item};
use crate::symbol::SymbolId;
use crate::types::{FloatType, IntType, Type};
use crate::walk_ref::visit_expression;

/// Whether any function of `items` is reached through an island.
pub fn has_island_functions<'item>(items: impl IntoIterator<Item = &'item Item>) -> bool {
    let is_island = |function: &Function| matches!(function.code, Code::Island(_));
    items.into_iter().any(|item| match item {
        Item::Function(function) => is_island(function),
        Item::Impl(implementation) => implementation.functions.iter().any(is_island),
        Item::Trait(trait_item) => trait_item
            .methods
            .iter()
            .filter_map(|method| method.default.as_ref())
            .any(is_island),
        Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => false,
    })
}

/// Whether any of `items` that `reached` names is an island function or holds one, counting
/// only the members `reached` names of an inherent impl.
pub fn reaches_island_functions<'item>(
    items: impl IntoIterator<Item = &'item Item>,
    reached: &BTreeSet<SymbolId>,
) -> bool {
    island_symbols(items)
        .iter()
        .any(|symbol| reached.contains(symbol))
}

/// Whether any of `items` that `reached` names is a type the island holds whose values generated
/// code lets go of through it, which the crate's code calls the island to drop.
pub fn releases_island_values<'item>(
    items: impl IntoIterator<Item = &'item Item>,
    reached: &BTreeSet<SymbolId>,
) -> bool {
    items.into_iter().any(|item| {
        matches!(item, Item::Adt(adt)
            if reached.contains(&adt.symbol)
                && matches!(&adt.representation, Representation::Opaque(opaque)
                    if opaque.drop.is_some()))
    })
}

/// The symbols of `items` by which a crate reaches an island function: an inherent impl's island
/// functions, and every other item that is one or holds one.
pub fn island_symbols<'item>(items: impl IntoIterator<Item = &'item Item>) -> Vec<SymbolId> {
    let mut symbols = Vec::new();
    for item in items {
        match item {
            Item::Impl(implementation) if implementation.trait_ref.is_none() => {
                symbols.extend(
                    implementation
                        .functions
                        .iter()
                        .filter(|function| matches!(function.code, Code::Island(_)))
                        .map(|function| function.symbol),
                );
            }
            Item::Adt(_)
            | Item::TypeAlias(_)
            | Item::Constant(_)
            | Item::Function(_)
            | Item::Trait(_)
            | Item::Impl(_) => {
                if has_island_functions(std::iter::once(item)) {
                    symbols.push(item.symbol());
                }
            }
        }
    }
    symbols
}

/// Where the island a crate's generated code calls into is.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum IslandHome {
    /// It has none.
    None,
    /// Its own, beside its root module: it has island functions, or a crate it links does.
    Own,
    /// The program's, at this path of the output: the crate is a dependency, whose island
    /// functions are compiled into the island of the package that uses them.
    Program(std::path::PathBuf),
}

/// A value that crosses an island's boundary as one value of the machine.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scalar {
    Bool,
    Char,
    Int(IntType),
    Float(FloatType),
}

impl Scalar {
    /// The scalar `ty` is, when it is one.
    pub fn of(ty: &Type) -> Option<Scalar> {
        match ty {
            Type::Bool => Some(Scalar::Bool),
            Type::Char => Some(Scalar::Char),
            Type::Int(int) => Some(Scalar::Int(*int)),
            Type::Float(float) => Some(Scalar::Float(*float)),
            Type::Unit
            | Type::Never
            | Type::Str
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Host(_) => None,
        }
    }

    /// The type as Rust spells it.
    pub fn rust_name(self) -> &'static str {
        match self {
            Scalar::Bool => "bool",
            Scalar::Char => "char",
            Scalar::Int(IntType::I8) => "i8",
            Scalar::Int(IntType::I16) => "i16",
            Scalar::Int(IntType::I32) => "i32",
            Scalar::Int(IntType::I64) => "i64",
            Scalar::Int(IntType::I128) => "i128",
            Scalar::Int(IntType::Isize) => "isize",
            Scalar::Int(IntType::U8) => "u8",
            Scalar::Int(IntType::U16) => "u16",
            Scalar::Int(IntType::U32) => "u32",
            Scalar::Int(IntType::U64) => "u64",
            Scalar::Int(IntType::U128) => "u128",
            Scalar::Int(IntType::Usize) => "usize",
            Scalar::Float(FloatType::F32) => "f32",
            Scalar::Float(FloatType::F64) => "f64",
        }
    }
}

/// How the export of a function whose values cross as themselves takes one parameter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DirectParam {
    /// One value of the machine.
    Scalar(Scalar),
    /// `&[S]`, handed as where its elements start and how many there are: only an island that
    /// shares the program's memory takes one so.
    Slice(Scalar),
    /// `&mut [S]`, handed the same way, which the function changes where the program holds it.
    SliceMut(Scalar),
    /// `&str`, handed as where its UTF-8 bytes start and how many there are.
    Text,
}

impl DirectParam {
    /// How a parameter of type `ty` is taken, when it can be taken as itself.
    pub fn of(ty: &Type) -> Option<DirectParam> {
        let Type::Reference { mutable, pointee } = ty else {
            return Scalar::of(ty).map(DirectParam::Scalar);
        };
        if let Type::Slice(element) = &**pointee {
            let scalar = Scalar::of(element)?;
            return Some(if *mutable {
                DirectParam::SliceMut(scalar)
            } else {
                DirectParam::Slice(scalar)
            });
        }
        (**pointee == Type::Str && !*mutable).then_some(DirectParam::Text)
    }
}

/// How the values of a call into an island cross.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Convention {
    /// Each is one value of the machine, or a slice of them or text the island borrows where
    /// the program holds it (`DirectParam`): the export takes and gives them as they are.
    Direct,
    /// The arguments are written as bytes for the export to read, and so is its answer.
    Bytes,
}

/// A parameter of an island function: the name it was given and its type.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct IslandParam {
    pub name: String,
    pub ty: Type,
}

/// A function set aside for an island, the export it is reached through, and how its values
/// cross to it.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Island {
    pub params: Vec<IslandParam>,
    pub reached: Reached,
}

/// The export an island function, or one instance of it, is reached through.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct IslandExport {
    pub name: String,
    pub convention: Convention,
    pub order: ReadOrder,
    /// The positions of the parameters lent to change whose changes the island sends home among
    /// the news of its cells, once the last value the call gives that borrows them is dropped.
    pub goes_home: Vec<u32>,
    pub lent_text: LentText,
    pub lent_values: LentValues,
}

/// How an export is lent text and runs of elements: with the allocation of the program's each lies
/// in and where there, where the function reads an address, so the island reads it where the
/// program has it (`rydshift_island`'s `wire/allocations.rs`); as copies of its own otherwise.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LentText {
    #[default]
    Copied,
    /// As `Placed`, where the function reads no address but may give back some of what it is lent,
    /// which the program finds in its own allocation. It is lent what the program has the place of
    /// already: nothing is held otherwise for it.
    GivenBack,
    Placed,
}

/// The order an export reads its parameters in, as their positions: one lent alone is read
/// after a value lent beside it that may hold it, so that it is the one that value holds. Empty
/// where it reads them as they are declared.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug, Default)]
pub struct ReadOrder(pub Vec<u32>);

impl ReadOrder {
    /// The positions of `count` parameters in the order they are read.
    pub fn positions(&self, count: usize) -> Vec<usize> {
        if self.0.is_empty() {
            return (0..count).collect();
        }
        self.0
            .iter()
            .filter_map(|position| usize::try_from(*position).ok())
            .collect()
    }
}

/// How translated code reaches an island function.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub enum Reached {
    /// Through one export, which takes and gives what the function does.
    Whole(IslandExport),
    /// Through one export at host proxies, in bytes: of a generic function, whose type
    /// parameters each stand for a value of the program's.
    Proxies {
        export: IslandExport,
        /// Where the locals of the methods' calls are declared.
        body: Box<Body>,
        proxied: Box<Proxied>,
    },
    /// Through an export for each instance the program makes of a generic function.
    Instances(Box<Instances>),
}

/// The instances of a generic island function the program makes, each an export of its own.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Instances {
    /// Where the locals of the conditions, and of the calls of the instances' proxies, are
    /// declared.
    pub body: Body,
    pub each: Vec<Instance>,
}

/// One instance of a generic island function.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Instance {
    /// Whether the function's generic arguments are the instance's.
    pub condition: Expression,
    /// Which instance it is, as every crate of the build knows it.
    pub identity: TypeIdentity,
    /// Each type the function is generic over, its impl's or trait's first, at the instance.
    pub arguments: Vec<Type>,
    /// The type of each parameter of the function at the instance, and of what it gives.
    pub params: Vec<Type>,
    pub output: Type,
    pub export: IslandExport,
    /// What its proxies call, where the instance is one at its constants alone, each type it is
    /// generic over a host proxy: one the island cannot name, as a closure's, is among them. Its
    /// arguments and answer then cross in bytes.
    pub proxied: Option<Box<Proxied>>,
}

impl Island {
    /// What its proxies call, where it is reached at them: through its one export, or the first
    /// instance at them, whose bounds fix what every other's do.
    pub fn proxied(&self) -> Option<&Proxied> {
        match &self.reached {
            Reached::Proxies { proxied, .. } => Some(proxied),
            Reached::Whole(_) => None,
            Reached::Instances(instances) => instances
                .each
                .iter()
                .find_map(|instance| instance.proxied.as_deref()),
        }
    }

    /// Where the locals of the code that reaches it are declared.
    pub fn body(&self) -> Option<&Body> {
        match &self.reached {
            Reached::Whole(_) => None,
            Reached::Proxies { body, .. } => Some(body),
            Reached::Instances(instances) => Some(&instances.body),
        }
    }

    /// Each expression of the code that reaches it.
    pub fn expressions(&self) -> Vec<&Expression> {
        match &self.reached {
            Reached::Whole(_) => Vec::new(),
            Reached::Proxies { body, proxied, .. } => std::iter::once(&body.value)
                .chain(proxied.calls())
                .collect(),
            Reached::Instances(instances) => std::iter::once(&instances.body.value)
                .chain(instances.each.iter().flat_map(|instance| {
                    std::iter::once(&instance.condition)
                        .chain(instance.proxied.iter().flat_map(|proxied| proxied.calls()))
                }))
                .collect(),
        }
    }

    /// Each expression of the code that reaches it, to change.
    pub fn expressions_mut(&mut self) -> Vec<&mut Expression> {
        match &mut self.reached {
            Reached::Whole(_) => Vec::new(),
            Reached::Proxies { body, proxied, .. } => std::iter::once(&mut body.value)
                .chain(proxied.calls_mut())
                .collect(),
            Reached::Instances(instances) => std::iter::once(&mut instances.body.value)
                .chain(instances.each.iter_mut().flat_map(|instance| {
                    std::iter::once(&mut instance.condition).chain(
                        instance
                            .proxied
                            .iter_mut()
                            .flat_map(|proxied| proxied.calls_mut()),
                    )
                }))
                .collect(),
        }
    }

    /// Each type a value crosses as beside the function's own parameters and output: what its
    /// proxies' methods take and give, and what each instance does.
    pub fn crossing_types(&self) -> Vec<&Type> {
        match &self.reached {
            Reached::Whole(_) => Vec::new(),
            Reached::Proxies { proxied, .. } => proxied.crossing_types().collect(),
            Reached::Instances(instances) => instances
                .each
                .iter()
                .flat_map(|instance| {
                    instance
                        .params
                        .iter()
                        .chain(std::iter::once(&instance.output))
                        .chain(
                            instance
                                .proxied
                                .iter()
                                .flat_map(|proxied| proxied.crossing_types()),
                        )
                })
                .collect(),
        }
    }
}

/// The program's implementations a generic island function reaches through the proxies of its
/// slots: its type parameters, and the associated types their bounds leave to the program's impls
/// (`docs/whitepaper/generic-islands.md`).
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Proxied {
    /// The type of each slot, a parameter or a projection, in the order the export reads the
    /// entries of their implementations.
    pub slots: Vec<Type>,
    /// How the program copies a value of each slot the bounds ask to be `Copy`.
    pub copies: Vec<Option<SlotCopy>>,
    /// A closure for each slot of a sized type that puts a value where a mutable reference says
    /// and gives what was there, as `mem::replace` does.
    pub replaces: Vec<Option<Expression>>,
    /// Each method a proxy forwards, at the number the island calls it by.
    pub methods: Vec<ProxiedMethod>,
    /// Each type parameter a bound of a type naming none of them fixes, which the island writes
    /// as that type: the records the methods' calls are handed are that type's.
    pub fixed: Vec<FixedParameter>,
}

impl Proxied {
    /// Each closure it holds: the methods' calls, the copies and the replacements.
    pub fn calls(&self) -> impl Iterator<Item = &Expression> {
        self.methods
            .iter()
            .map(|method| &method.call)
            .chain(self.copies.iter().flatten().map(|copied| &copied.copy))
            .chain(self.replaces.iter().flatten())
    }

    /// `calls`, to change.
    pub fn calls_mut(&mut self) -> impl Iterator<Item = &mut Expression> {
        self.methods
            .iter_mut()
            .map(|method| &mut method.call)
            .chain(
                self.copies
                    .iter_mut()
                    .flatten()
                    .map(|copied| &mut copied.copy),
            )
            .chain(self.replaces.iter_mut().flatten())
    }

    /// Each type a value crosses as through a method's call.
    pub fn crossing_types(&self) -> impl Iterator<Item = &Type> {
        self.methods.iter().flat_map(|method| {
            method
                .inputs
                .iter()
                .map(|(ty, _)| ty)
                .chain(std::iter::once(&method.output))
        })
    }
}

/// How the program copies a value of a slot, whose copies in the island are of one entry.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct SlotCopy {
    /// A closure that gives a copy of what it takes.
    pub copy: Expression,
    /// Whether the island may keep a copy past the call that handed it, which the program then
    /// holds for the rest of the run.
    pub outlasts: bool,
}

/// A type parameter of a generic island function a bound fixes, and the type it fixes it to.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct FixedParameter {
    pub parameter: GenericParamId,
    pub ty: Type,
}

/// A method a proxy forwards to the program's implementation.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ProxiedMethod {
    /// The place of the slot whose proxy forwards it: a method with no receiver is called for
    /// the slot's implementations.
    pub slot: usize,
    pub receiver: Receiver,
    /// A closure that calls the program's implementation with the method's arguments.
    pub call: Expression,
    /// The type of each argument, the receiver first, and how the island hands it.
    pub inputs: Vec<(Type, Handed)>,
    pub output: Type,
    pub answered: Answered,
}

/// A trait object whose `Rc`s and `Arc`s cross to the crate's island, each allocation one both
/// sides share (`wire/objects.rs` of the island's codec).
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct SharedObject {
    /// The program's function that makes the object of a box of the island value the program
    /// holds an object of the island's as.
    pub shares: SymbolId,
    /// The island function generic over the object, whose proxy is what the island holds the
    /// program's objects as: its binding makes the holder of their entries, and calls nothing.
    pub registers: SymbolId,
    /// The program's function that calls `registers` at the object, which gives the holder of
    /// the program's objects of it where it is translated, and is never run in Rust.
    pub holds: SymbolId,
}

impl SharedObject {
    /// The call of `registers` at the object in `body`, the body of `holds`, and the object.
    pub fn holder_call<'ir>(&self, body: &'ir Body) -> Option<(&'ir Expression, &'ir Type)> {
        let mut found = None;
        visit_expression(&body.value, &mut |expression| {
            if let ExpressionKind::Call { call, .. } = &expression.kind
                && matches!(call.item, CallItem::Function(called) if called == self.registers)
                && let Some(object) = call.type_arguments.first()
            {
                found = Some((expression, object));
            }
        });
        found
    }
}
