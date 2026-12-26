//! Items and the declarations owned by traits and impls.

use std::borrow::Cow;

use super::adt::Adt;
use super::body::Body;
use super::call::Proof;
use super::expression::{Expression, ExpressionKind};
use super::generics::{
    GenericParamId, GenericParamKind, Generics, ProjectionEquality, TraitRef,
};
use super::host::HostProtocol;
use super::symbol::{LocalId, PanicLocation, SpanId, SymbolId};
use super::types::{AssociatedTypeId, Type};
use crate::island::home::Island;

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub enum Item {
    Adt(Adt),
    TypeAlias(TypeAlias),
    Constant(Box<Constant>),
    Function(Function),
    Trait(Trait),
    Impl(Impl),
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct TypeAlias {
    pub symbol: SymbolId,
    pub generics: Generics,
    pub ty: Type,
    pub reachable: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Constant {
    pub symbol: SymbolId,
    pub ty: Type,
    /// Its value, with the locals a block of it declares.
    pub body: Body,
    pub kind: ConstantKind,
    pub reachable: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConstantKind {
    Const(ConstantRead),
    Static {
        mutable: bool,
        /// How many bytes rustc lays it out in.
        size: u64,
    },
    /// A `thread_local!`: its type is the `LocalKey` of each thread's value, and its body is the
    /// initializer that makes a thread's value the first time the thread reads it.
    ThreadLocal(ThreadLocalInit),
}

/// How a `thread_local!` gives each thread its value: by its initializer the first time the thread
/// reads it, or, for one written `const { .. }`, as the thread starts, so that a `set` replaces
/// and drops that value rather than stands in for it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThreadLocalInit {
    Lazy,
    Const,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ConstantRead {
    Shared,
    Copied,
    Fresh,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Function {
    pub symbol: SymbolId,
    pub kind: FunctionKind,
    pub caller: CallerKind,
    /// For a method of a trait's impl, whether a call of the trait's method hands the caller's
    /// location, which this method then receives whether or not it tracks. `None` for any other
    /// function.
    pub requirement: Option<RequirementCaller>,
    /// What each parameter's borrow outlives, in order: see `Lending`.
    pub lending: Vec<Lending>,
    pub generics: Generics,
    pub output: Type,
    pub code: Code,
    /// Whether code outside this crate can call the function.
    pub reachable: bool,
    /// For an impl's own of a provided method of an iterator trait, the generics the trait
    /// declares the method with, at this impl and in this function's parameters: what a call
    /// through a bound hands it.
    pub declared: Option<Box<Generics>>,
}

/// Whether a function receives its own caller's location.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CallerKind {
    Own,
    /// `#[track_caller]`. Where Rust calls it with no caller to hand on, from a trait object's
    /// entry for an impl whose trait method does not track, it reports its `definition`.
    Tracked {
        definition: PanicLocation,
    },
}

impl CallerKind {
    pub fn tracks(self) -> bool {
        match self {
            Self::Own => false,
            Self::Tracked { .. } => true,
        }
    }
}

/// Whether a parameter's `&mut` borrow ends with the call: nothing the call gives back or keeps
/// holds it, so the place it reaches is the callee's only for the call. A parameter of any other
/// type is `Kept`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lending {
    /// A `&'r mut T` whose `'r` is the function's own and named nowhere else in its signature:
    /// nothing the call gives back or keeps can hold the borrow.
    Passed,
    /// Anything else: the borrow may outlive the call, or the parameter is no `&mut`.
    Kept,
}

impl Lending {
    pub fn passed(self) -> bool {
        match self {
            Self::Passed => true,
            Self::Kept => false,
        }
    }
}

/// Whether a call of a trait's method hands the caller's location.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum RequirementCaller {
    /// Neither the method nor any impl that can exist outside the crate tracks its caller.
    Own,
    /// The method is declared `#[track_caller]`, so every impl tracks, and every call hands the
    /// location, a call through a trait object too.
    Tracked,
    /// An impl of it tracks, or another crate may add a tracked impl of a public user trait. A
    /// call through a bound hands the location, which an impl that does not track ignores; a
    /// trait object hands none, and its entry for a tracked impl hands the impl method's
    /// definition, as Rust's shim does.
    ImplTracked,
}

impl RequirementCaller {
    /// Whether a call through a bound hands the location.
    pub fn handed(self) -> bool {
        match self {
            Self::Own => false,
            Self::Tracked | Self::ImplTracked => true,
        }
    }
}

/// What Rust declared a function as.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum FunctionKind {
    Function,
    /// A generic constant: Rust evaluates it again wherever it is read, so it is a function
    /// of its generics, of no parameters, called at each read. It keeps the name Rust gives it.
    Constant,
}

/// What a function is made of: a body to translate, or an export of an island to reach.
/// Serialized as `link/held.rs` writes it.
#[derive(Debug)]
pub enum Code {
    /// The parameters bind locals of the body.
    Body {
        params: Vec<Param>,
        body: Box<Body>,
    },
    Island(Island),
    /// A function whose body is not held: of a crate linked as its declarations, whose body only
    /// the generation of its own crate holds, or of the crate a session resolves once the session
    /// has written the body out (`held::HeldItems`). Its parameters, the proofs `Body::erased`
    /// gives of its body, and where the body is among its crate's bodies, where it was written.
    Declared {
        params: Vec<Param>,
        erased: Vec<Proof>,
        held: Option<u32>,
    },
}

impl Function {
    /// The declared type of each parameter, in order: what whoever uses the function from
    /// outside needs of its parameters, and all it needs.
    pub fn parameter_types(&self) -> Vec<Cow<'_, Type>> {
        match &self.code {
            Code::Body { params, .. } | Code::Declared { params, .. } => params
                .iter()
                .map(|param| Cow::Borrowed(&param.ty))
                .collect(),
            Code::Island(island) => island
                .params
                .iter()
                .map(|param| Cow::Borrowed(&param.ty))
                .collect(),
        }
    }

    /// The declared type of the parameter at `index`.
    pub fn parameter_type(&self, index: usize) -> Option<Cow<'_, Type>> {
        self.parameter_types().into_iter().nth(index)
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Trait {
    pub symbol: SymbolId,
    pub generics: Generics,
    pub supertraits: Vec<TraitRef>,
    pub methods: Vec<TraitMethod>,
    pub associated_types: Vec<AssociatedTypeDeclaration>,
    pub associated_constants: Vec<AssociatedConstantDeclaration>,
    pub reachable: bool,
    /// Whether a trait object of it can be made, as rustc decides.
    pub dyn_compatible: bool,
    /// The platform's protocol the trait stands for, where it is one: its methods are the
    /// protocol's requirements. An omitted adapter method leaves its platform default in place.
    pub host: Option<HostProtocol>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct TraitMethod {
    pub symbol: SymbolId,
    pub caller: RequirementCaller,
    /// What each parameter's borrow outlives, in order, which every impl's method takes too.
    pub lending: Vec<Lending>,
    pub generics: Generics,
    pub params: Vec<Type>,
    pub output: Type,
    pub default: Option<Function>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct AssociatedTypeDeclaration {
    pub id: AssociatedTypeId,
    /// Whether this associated type is generic over a type or a constant of its own, whose value
    /// cannot be a record-level member.
    pub has_own_generics: bool,
    /// Its own type and const parameters, in order.
    pub own_params: Vec<super::generics::GenericParam>,
    /// Whether this declaration is unavailable through a trait object because it requires
    /// `Self: Sized`.
    pub requires_sized_self: bool,
    pub bounds: Vec<TraitRef>,
    /// The bounds it declares of its own parameters, `U: Debug` of `type Pair<U> where U: Debug`,
    /// with the records they imply: the record of each of `bounds` an impl gives is made of the
    /// records of these, which a use of the type hands at the arguments it gives its parameters.
    pub own_bounds: Vec<TraitRef>,
    /// What `own_bounds` fix their own associated types as: `Item = (Self::Id, T)` of
    /// `where I: Iterator<Item = (Self::Id, T)>`.
    pub own_projections: Vec<ProjectionEquality>,
    /// What its bounds fix their own associated types as: `Item = u8` of
    /// `type Bytes: Iterator<Item = u8>`.
    pub projections: Vec<ProjectionEquality>,
    pub default: Option<Type>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct AssociatedConstantDeclaration {
    pub symbol: SymbolId,
    pub ty: Type,
    pub default: Option<Constant>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Impl {
    pub symbol: SymbolId,
    pub trait_ref: Option<TraitRef>,
    pub self_ty: Type,
    pub generics: Generics,
    pub functions: Vec<Function>,
    /// Of an impl by which a type conforms to a protocol of Swift's itself, the proof that what
    /// each function gives conforms to what its requirement says it does.
    pub given: Vec<Proof>,
    pub associated_types: Vec<AssociatedTypeValue>,
    pub associated_constants: Vec<Constant>,
    /// Parts of `Self` that a `Copy` impl copies through a bound. Empty for every other impl.
    pub copy_parts: Vec<Proof>,
    /// The bounds the trait declares, proved for this impl, in the order the trait lists them.
    /// A default method is called with them. The bound of `Self` by the trait itself has none:
    /// the impl is that proof.
    pub trait_bounds: Vec<Option<Proof>>,
    /// What the impls of those bounds, and of the bounds of the trait's associated types, fix
    /// their associated types at for the impl's type.
    pub fixed: Vec<ProjectionEquality>,
}

impl Impl {
    /// Whether its functions are members of its type's object: an impl of no trait for a type
    /// of a crate. A type of the platform's has no object, and the functions of an impl of it
    /// are functions of the impl's module, as a trait impl's are.
    pub fn on_its_type(&self) -> bool {
        self.trait_ref.is_none() && matches!(self.self_ty.peel_references(), Type::Adt(..))
    }

    /// What each shared reference that names a type parameter refers to in the types code holding
    /// the trait's parameters has of this impl: the type it is for, what its trait is at, and what
    /// it declares the associated types as; with the type that is at `arguments`, the impl's type
    /// arguments.
    pub fn handed_references(&self, arguments: &[Type]) -> Vec<(Type, Type)> {
        let Some(trait_ref) = &self.trait_ref else {
            return Vec::new();
        };
        let declared = self.associated_types.iter().map(|associated| &associated.ty);
        let mut referred = Vec::new();
        for ty in std::iter::once(&trait_ref.self_ty)
            .chain(trait_ref.types())
            .chain(declared)
        {
            ty.shared_pointees(&mut referred);
        }
        let given: Vec<(&GenericParamId, &Type)> = self
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| &param.id)
            .zip(arguments)
            .collect();
        let at = |id: &GenericParamId| {
            let found = given.iter().find(|(param, _)| *param == id);
            found.map(|(_, argument)| (*argument).clone())
        };
        referred
            .into_iter()
            .filter(Type::mentions_parameters)
            .map(|pointee| {
                let actual = pointee.with_parameters(&at);
                (pointee, actual)
            })
            .collect()
    }
}

#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct AssociatedTypeValue {
    pub id: AssociatedTypeId,
    /// Whether the declaration is generic over a type or a constant of its own.
    pub has_own_generics: bool,
    /// The parameters of its own that `ty` names, in order: the impl's item's where it writes the
    /// type, the trait's where it takes the default.
    pub own_params: Vec<super::generics::GenericParam>,
    pub ty: Type,
    pub proofs: Vec<Proof>,
}

impl Item {
    /// The item's own symbol.
    pub fn symbol(&self) -> SymbolId {
        match self {
            Item::Adt(adt) => adt.symbol,
            Item::TypeAlias(alias) => alias.symbol,
            Item::Constant(constant) => constant.symbol,
            Item::Function(function) => function.symbol,
            Item::Trait(trait_item) => trait_item.symbol,
            Item::Impl(implementation) => implementation.symbol,
        }
    }

    /// The item's own symbol and those of what is declared in it: an impl's functions and
    /// associated items, a trait's methods and associated items.
    pub fn declared_symbols(&self) -> Vec<SymbolId> {
        let mut symbols = vec![self.symbol()];
        match self {
            Item::Trait(trait_item) => {
                for method in &trait_item.methods {
                    symbols.push(method.symbol);
                    symbols.extend(method.default.as_ref().map(|function| function.symbol));
                }
                for constant in &trait_item.associated_constants {
                    symbols.push(constant.symbol);
                    symbols.extend(constant.default.as_ref().map(|value| value.symbol));
                }
                symbols.extend(trait_item.associated_types.iter().filter_map(|associated| {
                    match associated.id {
                        AssociatedTypeId::User(symbol) => Some(symbol),
                        AssociatedTypeId::Std(_) => None,
                    }
                }));
            }
            Item::Impl(implementation) => {
                symbols.extend(
                    implementation
                        .functions
                        .iter()
                        .map(|function| function.symbol),
                );
                symbols.extend(
                    implementation
                        .associated_constants
                        .iter()
                        .map(|constant| constant.symbol),
                );
                symbols.extend(
                    implementation.associated_types.iter().filter_map(
                        |associated| match associated.id {
                            AssociatedTypeId::User(symbol) => Some(symbol),
                            AssociatedTypeId::Std(_) => None,
                        },
                    ),
                );
            }
            Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) | Item::Function(_) => {}
        }
        symbols
    }

    pub fn function(&self, symbol: SymbolId) -> Option<&Function> {
        match self {
            Item::Function(function) if function.symbol == symbol => Some(function),
            Item::Impl(implementation) => implementation
                .functions
                .iter()
                .find(|function| function.symbol == symbol),
            Item::Trait(trait_item) => trait_item.methods.iter().find_map(|method| {
                method
                    .default
                    .as_ref()
                    .filter(|function| function.symbol == symbol)
            }),
            Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) | Item::Function(_) => None,
        }
    }

    /// Hands `visit` each function of the item: itself, an impl's methods, or a trait's defaults.
    pub fn functions_mut(&mut self, visit: &mut dyn FnMut(&mut Function)) {
        match self {
            Item::Function(function) => visit(function),
            Item::Impl(implementation) => implementation.functions.iter_mut().for_each(visit),
            Item::Trait(trait_item) => trait_item
                .methods
                .iter_mut()
                .filter_map(|method| method.default.as_mut())
                .for_each(visit),
            Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => {}
        }
    }

    /// Each function of the item: itself, an impl's methods, or a trait's defaults.
    pub fn functions(&self) -> Vec<&Function> {
        match self {
            Item::Function(function) => vec![function],
            Item::Impl(implementation) => implementation.functions.iter().collect(),
            Item::Trait(trait_item) => trait_item
                .methods
                .iter()
                .filter_map(|method| method.default.as_ref())
                .collect(),
            Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => Vec::new(),
        }
    }
}

/// A parameter: the local it binds and its type.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Param {
    pub local: LocalId,
    pub ty: Type,
    pub span: SpanId,
    /// An irrefutable pattern destructured from the temporary parameter binding.
    pub pattern: Option<super::pattern::Pattern>,
}

impl Param {
    /// What the pattern is matched against: the local, read where the parameter is bound. The
    /// parts the pattern takes move out of it there.
    pub fn scrutinee(&self) -> Expression {
        Expression {
            kind: ExpressionKind::Local(self.local),
            ty: self.ty.clone(),
            span: self.span,
        }
    }
}
