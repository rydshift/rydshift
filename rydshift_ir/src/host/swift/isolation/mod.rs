//! Which items of a crate, and of the crates it links, run on the main actor: only those Rust's
//! types put there, so that everything else runs on any thread, a thread's closure among it. Swift
//! checks the same of what the back end writes, and an item it could not check stays an error.

use std::collections::BTreeSet;

use super::{Completion, Isolation, SwiftHostType};
use crate::Crate;
use crate::adt::Adt;
use crate::call::{Call, CallItem, TraitId};
use crate::host::{HostCall, HostType};
use crate::item::{Code, Constant, ConstantKind, ConstantRead, Function, Impl, Item, Trait};
use crate::references::proofs::proofs_symbols;
use crate::references::{References, function_symbols, item_symbols};
use crate::symbol::{SymbolId, SymbolTable};
use crate::types::Type;

mod digests;
mod facts;
mod requirements;

use digests::Known;
pub use digests::{BodyDigest, bound_types, digests};
pub use facts::BodyFacts;
use requirements::{conforms_itself, requirement_nodes};

/// What runs on the main actor, of a crate and the crates it links.
#[derive(Default, Debug)]
pub struct MainActorItems {
    /// Functions, methods, defaults of traits, and constants made anew at each read.
    functions: BTreeSet<SymbolId>,
    /// Trait impls whose witness conforms on the main actor, and so every method of it.
    conformances: BTreeSet<SymbolId>,
    /// Structs and enums whose drop glue runs on the main actor.
    glued: BTreeSet<SymbolId>,
    /// Structs and enums whose values are bound to the main thread by what their fields hold.
    bound: BTreeSet<SymbolId>,
    /// Statics, and constants made once, whose value code of the main actor makes.
    made_on_main: BTreeSet<SymbolId>,
    /// Requirements of protocols a type conforms to itself, as generic code asks them of one.
    requirements: BTreeSet<SymbolId>,
}

impl MainActorItems {
    pub fn of(krate: &Crate) -> Result<MainActorItems, String> {
        let known = Known::of(krate);
        let items = items(krate)?;
        let nodes = nodes(krate, &items, &known);
        Ok(settle(&nodes, known.bound))
    }

    /// Whether the function, method, default or constant made at each read `symbol` runs on the
    /// main actor.
    pub fn runs_on_main(&self, symbol: SymbolId) -> bool {
        self.functions.contains(&symbol)
    }

    /// Whether the witness of the trait impl `implementation` conforms on the main actor.
    pub fn conforms_on_main(&self, implementation: SymbolId) -> bool {
        self.conformances.contains(&implementation)
    }

    /// Whether the drop glue of the struct or enum `adt` runs on the main actor.
    pub fn drops_on_main(&self, adt: SymbolId) -> bool {
        self.glued.contains(&adt)
    }

    /// Whether dropping a value of `ty` runs glue of the main actor's.
    pub fn glue_on_main(&self, ty: &Type) -> bool {
        holds(ty, Held::Glue, &self.glued)
    }

    /// Whether code of the main actor makes the value of the static or constant `symbol`, which
    /// Swift makes wherever it is first read.
    pub fn made_on_main(&self, symbol: SymbolId) -> bool {
        self.made_on_main.contains(&symbol)
    }

    /// Whether the requirement `method`, of a protocol a type conforms to itself, runs on the main
    /// actor.
    pub fn requires_main(&self, method: SymbolId) -> bool {
        self.requirements.contains(&method)
    }

    /// Whether a value of `ty` is bound to the main thread.
    pub fn is_bound(&self, ty: &Type) -> bool {
        holds(ty, Held::Bound, &self.bound)
    }

    /// Whether `named` names an item of the main actor's or a type that puts code there.
    fn names_main(&self, named: &BTreeSet<SymbolId>) -> bool {
        self.calls_main(named)
            || named.iter().any(|symbol| {
                self.glued.contains(symbol)
                    || self.bound.contains(symbol)
                    || self.made_on_main.contains(symbol)
            })
    }

    /// Whether `named` calls code of the main actor's or uses a conformance isolated to it.
    fn calls_main(&self, named: &BTreeSet<SymbolId>) -> bool {
        named
            .iter()
            .any(|symbol| self.functions.contains(symbol) || self.conformances.contains(symbol))
    }

    /// Admits `node` where what is known so far puts it on the main actor: whether it is new.
    fn admit(&mut self, node: &Node<'_>) -> bool {
        match &node.kind {
            NodeKind::Function { conformance } => {
                let main = node.itself
                    || self.names_main(&node.named)
                    || !self.requirements.is_disjoint(&node.asked)
                    || conformance.is_some_and(|symbol| self.conformances.contains(&symbol));
                main && self.functions.insert(node.symbol)
            }
            NodeKind::Conformance { methods } => {
                let main = node.itself
                    || self.names_main(&node.named)
                    || !self.requirements.is_disjoint(&node.asked)
                    || methods.iter().any(|symbol| self.functions.contains(symbol));
                main && self.conformances.insert(node.symbol)
            }
            NodeKind::Made => {
                let main = node.itself
                    || self.calls_main(&node.named)
                    || !self.requirements.is_disjoint(&node.asked);
                main && self.made_on_main.insert(node.symbol)
            }
            NodeKind::Requirement => {
                let main = node.itself || self.calls_main(&node.named);
                main && self.requirements.insert(node.symbol)
            }
            NodeKind::Glued { destructor, fields } => {
                let main = destructor.is_some_and(|symbol| self.functions.contains(&symbol))
                    || fields.iter().any(|ty| holds(ty, Held::Glue, &self.glued));
                main && self.glued.insert(node.symbol)
            }
        }
    }
}

/// An item of the analysis, and what decides whether it runs on the main actor.
struct Node<'ir> {
    symbol: SymbolId,
    kind: NodeKind<'ir>,
    /// Whether it is the main actor's whatever else is: what it takes, holds or calls says so.
    itself: bool,
    /// The items it names.
    named: BTreeSet<SymbolId>,
    /// The methods of traits it calls.
    asked: BTreeSet<SymbolId>,
}

enum NodeKind<'ir> {
    /// A function, a method, a default of a trait or a constant made at each read: a method of a
    /// trait impl is the main actor's where the impl's witness is.
    Function { conformance: Option<SymbolId> },
    /// A trait impl, with its methods and the defaults of its trait it takes.
    Conformance { methods: Vec<SymbolId> },
    /// A static, or a constant made once, which Swift makes where it is first read.
    Made,
    /// A requirement of a protocol a type conforms to itself, which names what meets it.
    Requirement,
    /// A struct or an enum, whose glue runs its destructor and drops what its fields hold.
    Glued {
        destructor: Option<SymbolId>,
        fields: Vec<&'ir Type>,
    },
}

/// What a walk of an item's code names, and whether it calls a binding of the main actor's or one
/// Swift awaits, whose task the main actor runs.
#[derive(Default)]
struct Named {
    symbols: BTreeSet<SymbolId>,
    asked: BTreeSet<SymbolId>,
    calls_main: bool,
}

impl References for Named {
    fn symbol(&mut self, symbol: SymbolId) {
        self.symbols.insert(symbol);
    }

    fn call(&mut self, call: &Call) {
        if let CallItem::Host(host) = &call.item
            && let HostCall::Swift(swift) = host.as_ref()
            && (swift.isolation == Isolation::MainActor || swift.completion == Completion::Awaited)
        {
            self.calls_main = true;
        }
    }

    fn trait_method(&mut self, method: SymbolId) {
        self.asked.insert(method);
    }
}

/// What a walk of a type looks for: a value bound to the main thread, which a reference to it is
/// too, or glue a value owns.
#[derive(Clone, Copy)]
enum Held {
    Bound,
    Glue,
}

/// Whether `ty` holds a value of the platform's bound to the main thread, where `held` looks for
/// one, or of a struct or an enum among `adts`.
fn holds(ty: &Type, held: Held, adts: &BTreeSet<SymbolId>) -> bool {
    let inner = |part: &Type| holds(part, held, adts);
    match ty {
        Type::Adt(symbol, arguments, _) => adts.contains(symbol) || arguments.iter().any(inner),
        Type::Std(_, arguments) => arguments.iter().any(inner),
        Type::Tuple(fields) => fields.iter().any(inner),
        Type::Array { element, .. } | Type::Slice(element) => inner(element),
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => match held {
            Held::Bound => inner(pointee),
            Held::Glue => false,
        },
        Type::Host(host) => match held {
            Held::Bound => bound_host(host) || host.arguments().iter().any(inner),
            Held::Glue => false,
        },
        // A closure or an object is made where what it holds is, and called where it is handed.
        Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_) => false,
    }
}

/// Whether a value of the platform's type `host` is bound to the main thread: the proof that code
/// runs there, a handle to an object of the main actor's, or what Swift awaits.
fn bound_host(host: &HostType) -> bool {
    match host {
        HostType::Swift(SwiftHostType::MainThread | SwiftHostType::Pending { .. }) => true,
        HostType::Swift(
            SwiftHostType::Class { isolation, .. } | SwiftHostType::Existential { isolation, .. },
        ) => *isolation == Isolation::MainActor,
        HostType::Swift(
            SwiftHostType::Structure { .. }
            | SwiftHostType::Error
            | SwiftHostType::Platform
            | SwiftHostType::Available(_)
            | SwiftHostType::Opaque { .. },
        )
        | HostType::Web(_) => false,
    }
}

/// Every item of `krate` and of the crates it links, each linked crate read whole.
fn items(krate: &Crate) -> Result<Vec<&Item>, String> {
    Ok(krate
        .all_modules()?
        .flat_map(|module| &module.items)
        .collect())
}

fn field_types(adt: &Adt) -> impl Iterator<Item = &Type> {
    adt.fields()
        .into_iter()
        .flat_map(|fields| &fields.variants)
        .flat_map(|variant| &variant.fields)
        .map(|field| &field.ty)
}

/// Every node of `krate`'s items and its links'.
fn nodes<'ir>(krate: &'ir Crate, items: &[&'ir Item], known: &Known<'ir>) -> Vec<Node<'ir>> {
    let bound = &known.bound;
    let traits: Vec<&Trait> = items
        .iter()
        .filter_map(|item| {
            if let Item::Trait(trait_item) = item {
                Some(trait_item)
            } else {
                None
            }
        })
        .collect();
    let mut nodes = Vec::new();
    for item in items.iter().copied() {
        match item {
            Item::Function(function) => nodes.push(function_node(function, None, known)),
            Item::Trait(trait_item) => {
                nodes.extend(requirement_nodes(krate, items, trait_item, bound));
                nodes.extend(
                    trait_item
                        .methods
                        .iter()
                        .filter_map(|method| method.default.as_ref())
                        .map(|default| function_node(default, None, known)),
                );
            }
            Item::Impl(implementation) => {
                impl_nodes(
                    &krate.symbols,
                    &traits,
                    item,
                    implementation,
                    known,
                    &mut nodes,
                );
            }
            Item::Constant(constant) => nodes.push(constant_node(item, constant, bound)),
            Item::Adt(adt) => nodes.push(Node {
                symbol: adt.symbol,
                kind: NodeKind::Glued {
                    destructor: adt.destructor,
                    fields: field_types(adt).collect(),
                },
                itself: false,
                named: BTreeSet::new(),
                asked: BTreeSet::new(),
            }),
            Item::TypeAlias(_) => {}
        }
    }
    nodes
}

/// The node of `function`, a method of the trait impl `conformance` where it is one.
fn function_node<'ir>(
    function: &'ir Function,
    conformance: Option<SymbolId>,
    known: &Known<'ir>,
) -> Node<'ir> {
    if let Some(node) = known.declared(function, NodeKind::Function { conformance }) {
        return node;
    }
    let bound = &known.bound;
    if let Some(facts) = BodyFacts::of(function) {
        return facts.node(function.symbol, NodeKind::Function { conformance }, bound);
    }
    let mut named = Named::default();
    function_symbols(function, &mut named);
    let held = |ty: &Type| holds(ty, Held::Bound, bound);
    let takes = match &function.code {
        Code::Body { params, .. } | Code::Declared { params, .. } => {
            params.iter().map(|param| &param.ty).any(held)
        }
        Code::Island(island) => island.params.iter().any(|param| held(&param.ty)),
    };
    Node {
        symbol: function.symbol,
        kind: NodeKind::Function { conformance },
        itself: named.calls_main || takes || held(&function.output),
        named: named.symbols,
        asked: named.asked,
    }
}

/// The nodes of `implementation`, the impl `item` is: each method, and the witness of a trait impl,
/// which conforms on the main actor where a method does, or a default of its trait it takes, and
/// where its trait stands for a protocol of the platform's.
fn impl_nodes<'ir>(
    symbols: &SymbolTable,
    traits: &[&Trait],
    item: &Item,
    implementation: &'ir Impl,
    known: &Known<'ir>,
    nodes: &mut Vec<Node<'ir>>,
) {
    let Some(trait_ref) = &implementation.trait_ref else {
        nodes.extend(
            implementation
                .functions
                .iter()
                .map(|function| function_node(function, None, known)),
        );
        return;
    };
    // A marker trait has no protocol, and its impl no witness.
    if let TraitId::Std(std_trait) = trait_ref.trait_id
        && std_trait.is_marker()
    {
        return;
    }
    let trait_item = match trait_ref.trait_id {
        TraitId::User(symbol) => traits
            .iter()
            .copied()
            .find(|trait_item| trait_item.symbol == symbol),
        TraitId::Std(_) => None,
    };
    // A type that conforms to a protocol of the platform's itself does by an extension of its own
    // or of its box, so its witness is no actor's, and each method is where it says it is.
    let direct = trait_item.is_some_and(conforms_itself);
    let conformance = (!direct).then_some(implementation.symbol);
    nodes.extend(
        implementation
            .functions
            .iter()
            .map(|function| function_node(function, conformance, known)),
    );
    if direct {
        return;
    }
    let name = |symbol: SymbolId| symbols.get(symbol).map(|symbol| symbol.name.as_str());
    let written: BTreeSet<&str> = implementation
        .functions
        .iter()
        .filter_map(|function| name(function.symbol))
        .collect();
    let taken = trait_item
        .into_iter()
        .flat_map(|trait_item| &trait_item.methods)
        .filter(|method| name(method.symbol).is_none_or(|named| !written.contains(named)))
        .filter_map(|method| method.default.as_ref())
        .map(|default| default.symbol);
    let methods = implementation
        .functions
        .iter()
        .map(|function| function.symbol)
        .chain(taken)
        .collect();
    let mut named = Named::default();
    item_symbols(item, &mut named);
    let (declared, asked) = known.declared_names(&implementation.functions);
    named.symbols.extend(declared);
    named.asked.extend(asked);
    for proof in implementation.trait_bounds.iter().flatten() {
        proofs_symbols(std::slice::from_ref(proof), &mut named);
    }
    nodes.push(Node {
        symbol: implementation.symbol,
        kind: NodeKind::Conformance { methods },
        itself: trait_item.is_some_and(|trait_item| trait_item.host.is_some()),
        named: named.symbols,
        asked: named.asked,
    });
}

/// The node of `constant`, the item `item` is: a function where it is made at each read, and
/// otherwise what Swift makes once, wherever it is first read.
fn constant_node(item: &Item, constant: &Constant, bound: &BTreeSet<SymbolId>) -> Node<'static> {
    let mut named = Named::default();
    item_symbols(item, &mut named);
    let (kind, itself) = match constant.kind {
        ConstantKind::Const(ConstantRead::Fresh) => (
            NodeKind::Function { conformance: None },
            named.calls_main || holds(&constant.ty, Held::Bound, bound),
        ),
        ConstantKind::Const(ConstantRead::Shared | ConstantRead::Copied)
        | ConstantKind::Static { .. }
        | ConstantKind::ThreadLocal(_) => (NodeKind::Made, named.calls_main),
    };
    Node {
        symbol: constant.symbol,
        kind,
        itself,
        named: named.symbols,
        asked: named.asked,
    }
}

/// What runs on the main actor once nothing more can be put there, starting from `bound`.
fn settle(nodes: &[Node<'_>], bound: BTreeSet<SymbolId>) -> MainActorItems {
    let mut main = MainActorItems {
        bound,
        ..MainActorItems::default()
    };
    loop {
        let mut grew = false;
        for node in nodes {
            grew |= main.admit(node);
        }
        if !grew {
            return main;
        }
    }
}

#[cfg(test)]
mod tests;
