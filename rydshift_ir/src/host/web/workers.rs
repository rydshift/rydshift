//! The functions a worker runs, as a place in the program writes them where they become values.

use super::{WebClass, WebType};
use crate::Module;
use crate::expression::{Expression, ExpressionKind};
use crate::item::{Code, Function};
use crate::references::{References, function_symbols};
use crate::symbol::{LocalId, SpanId, SymbolId};
use crate::types::Type;

/// What a worker's function is written of where it becomes a value: one entry, or one for each
/// instance of the generic function the place is written in, which picks its own as it runs by
/// the identities of its type arguments.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum WorkerFunction {
    Written(WorkerEntry),
    Instances(WorkerInstances),
}

/// A place written once for each instance rustc makes of the generic function around it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct WorkerInstances {
    /// The layouts of the enclosing function's type parameters, in the order its instances'
    /// keys name them: their identities are what picks an instance as the program runs.
    pub keyed_by: crate::layout::LayoutSite,
    /// The enclosing function's const parameters, whose values key an instance after its types.
    pub consts: Vec<crate::generics::GenericParamId>,
    pub instances: Vec<WorkerInstance>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct WorkerInstance {
    pub key: InstanceKey,
    pub entry: WorkerEntry,
    pub runs: WorkerRuns,
}

/// A closure written in a generic function that a worker's message may hold: its module registers
/// what makes it once for each instance rustc makes of the function, under the key of where it is
/// written and of the instance, which the place reads as the program runs.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ClosureInstances {
    pub span: crate::symbol::SpanId,
    /// The closure's path in every build of its crate, by which a crate that links this one
    /// registers it for the instances it makes.
    pub key: crate::link::ItemPath,
    /// The layouts of the enclosing function's type parameters, whose identities key an instance.
    pub keyed_by: crate::layout::LayoutSite,
    /// The enclosing function's const parameters, whose values key an instance after its types.
    pub consts: Vec<crate::generics::GenericParamId>,
    pub instances: Vec<EnclosingInstance>,
    /// The generic function it is written in.
    pub enclosing: SymbolId,
    /// The types of what it captures, in the enclosing function's generics, as `closure_captures`
    /// gives them: what a crate that links this one, which does not hold the function's body,
    /// registers it with. None where that function did not resolve, whose failure is reported
    /// or kept with it.
    pub captured: Option<Vec<Type>>,
}

impl ClosureInstances {
    /// Each of `closures` with the types of what it captures, read from the function in `modules`
    /// it is written in, or as `held` kept them of a body written out.
    pub fn with_captured(
        mut closures: Vec<Self>,
        modules: &[Module],
        held: &crate::held::HeldItems,
    ) -> Vec<Self> {
        for closure in &mut closures {
            closure.captured = modules
                .iter()
                .flat_map(|module| &module.items)
                .find_map(|item| item.function(closure.enclosing))
                .and_then(|function| match &function.code {
                    Code::Declared { held: Some(_), .. } => {
                        held.captured(closure.enclosing, closure.span)
                    }
                    Code::Body { .. } | Code::Island(_) | Code::Declared { held: None, .. } => {
                        // The last closure written at the span, as `HeldItems` keeps it.
                        closure_captures(function)
                            .into_iter()
                            .rev()
                            .find(|(span, _)| *span == closure.span)
                            .map(|(_, captured)| captured)
                    }
                });
        }
        closures
    }
}

/// The types of what each closure written in `function` captures, at the span it is written at,
/// as its module's function takes them: what it takes by value, what it reads of parts of locals,
/// then the whole locals it borrows.
pub fn closure_captures(function: &Function) -> Vec<(SpanId, Vec<Type>)> {
    let Code::Body { body, .. } = &function.code else {
        return Vec::new();
    };
    let mut finder = Closures { found: Vec::new() };
    function_symbols(function, &mut finder);
    finder
        .found
        .into_iter()
        .map(|(span, mut captured, borrowed)| {
            captured.extend(
                borrowed
                    .iter()
                    .filter_map(|local| body.local(*local).map(|declared| declared.ty.clone())),
            );
            (span, captured)
        })
        .collect()
}

/// What finds each closure written in a function, with the types of what it takes and reads and
/// the locals it borrows.
struct Closures {
    found: Vec<(SpanId, Vec<Type>, Vec<LocalId>)>,
}

impl References for Closures {
    fn symbol(&mut self, _symbol: SymbolId) {}

    fn closure(&mut self, closure: &Expression) {
        if let ExpressionKind::Closure {
            captures,
            lent,
            borrowed,
            ..
        } = &closure.kind
        {
            self.found.push((
                closure.span,
                captures
                    .iter()
                    .chain(lent)
                    .map(|capture| capture.value.ty.clone())
                    .collect(),
                borrowed.clone(),
            ));
        }
    }
}

/// A closure written in a generic function of a linked crate that a worker's message of this
/// crate may hold: the linked crate's module registers what makes it at an instance, which this
/// crate's registrations call for each instance of the function it makes.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct LinkedClosureInstances {
    /// The closure's path, which the linked crate's `ClosureInstances` carries too.
    pub key: crate::link::ItemPath,
    pub instances: Vec<EnclosingInstance>,
}

/// A generic function of a linked crate that makes functions values a worker's message of this
/// crate may hold: the linked crate's module registers what evaluates them at an instance, which
/// this crate's registrations call for each instance of the function it makes.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct LinkedValueInstances {
    pub function: crate::symbol::SymbolId,
    pub instances: Vec<EnclosingInstance>,
}

/// A generic function that makes a function, a constructor or a trait's method a value, which
/// a worker's message may hold as a function pointer: its module registers each such value once
/// for each instance rustc makes of the function, under the key of where it is made and of the
/// instance, and generic code reads the value registered there.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ValueInstances {
    pub function: crate::symbol::SymbolId,
    /// The layouts of the function's type parameters, whose identities key an instance.
    pub keyed_by: crate::layout::LayoutSite,
    /// The function's const parameters, whose values key an instance after its types.
    pub consts: Vec<crate::generics::GenericParamId>,
    pub instances: Vec<EnclosingInstance>,
}

/// An instance of a generic function: its key, and what a call of the function at it hands the
/// function, which code written in it reads.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct EnclosingInstance {
    pub key: InstanceKey,
    pub enclosing: crate::call::Call,
}

/// The identities of an instance's type arguments, then its const arguments, which the program
/// keys by their values as the place keys by its own const parameters'.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct InstanceKey {
    pub types: Vec<crate::call::TypeIdentity>,
    pub consts: Vec<crate::call::ConstArgument>,
}

/// What a worker runs at one instance of the generic function around the place.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum WorkerRuns {
    /// The function value the place makes, at this instance's arguments.
    Function(Box<crate::expression::Expression>),
    /// The closure the place makes, written in the enclosing function, which `enclosing`, a
    /// call of that function at this instance's arguments, hands what its generics are.
    Closure { enclosing: Box<crate::call::Call> },
}

impl WorkerFunction {
    /// Every entry, one for each instance where there are instances.
    pub fn entries(&self) -> Vec<&WorkerEntry> {
        match self {
            WorkerFunction::Written(entry) => vec![entry],
            WorkerFunction::Instances(instances) => instances
                .instances
                .iter()
                .map(|instance| &instance.entry)
                .collect(),
        }
    }
}

/// The types of the messages a worker is sent and sends, each crossing as bytes. The function it
/// runs is the value handed, whose worker module the place it became that value wrote and
/// registered for it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct WorkerEntry {
    /// What the program sends the worker.
    pub sent: Type,
    /// What the worker sends back.
    pub answered: Type,
    /// What a decoded collection of the messages keeps to go on as the sent one did: how a
    /// hash map's or set's keys hash and compare and what builds its hashers, how a tree's keys
    /// order, how a heap's elements compare.
    pub proofs: Vec<crate::call::Proof>,
}

impl WorkerEntry {
    /// The function of the crate's a worker runs, which the module written for it imports, where
    /// `operand`, made the function pointer `pointer`, names one as a value and `pointer` is what
    /// a worker is spawned with.
    pub fn named(operand: &crate::expression::Expression, pointer: &Type) -> Option<SymbolId> {
        Self::messages(pointer)?;
        let crate::expression::ExpressionKind::Item(symbol) = &operand.kind else {
            return None;
        };
        Some(*symbol)
    }

    /// The types of the messages of a worker spawned with a function of the type `pointer`,
    /// where it is the type a worker is spawned with.
    pub fn messages(pointer: &Type) -> Option<&[Type]> {
        let Type::Function { params, .. } = pointer else {
            return None;
        };
        let [Type::Host(host)] = params.as_slice() else {
            return None;
        };
        let crate::host::HostType::Web(WebType::Runtime {
            class: WebClass::WorkerScope,
            arguments,
        }) = host.as_ref()
        else {
            return None;
        };
        Some(arguments)
    }
}
