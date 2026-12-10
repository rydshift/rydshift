//! What a function's body says of the main actor before the types bound to the main thread are
//! known: what it names, the trait methods it calls, whether it calls code of the main actor, and
//! the structs and enums its types hold, which put it there once any of them is bound. A session
//! keeps these of a body it has written out (`held::HeldItems`).

use std::collections::BTreeSet;

use super::{BodyDigest, Named, Node, NodeKind, bound_host};
use crate::item::{Code, Function};
use crate::references::function_symbols;
use crate::symbol::SymbolId;
use crate::types::Type;

#[derive(Clone, Debug)]
pub struct BodyFacts {
    named: BTreeSet<SymbolId>,
    asked: BTreeSet<SymbolId>,
    calls_main: bool,
    /// Whether what it takes, holds or gives holds a value of the platform's bound to the main
    /// thread.
    bound_host: bool,
    /// The structs and enums what it takes, holds or gives holds, through references too.
    adts: BTreeSet<SymbolId>,
}

impl BodyFacts {
    /// What the body of `function` says, where it has one.
    pub fn of(function: &Function) -> Option<Self> {
        let Code::Body { params, body } = &function.code else {
            return None;
        };
        let mut named = Named::default();
        function_symbols(function, &mut named);
        let mut facts = BodyFacts {
            named: named.symbols,
            asked: named.asked,
            calls_main: named.calls_main,
            bound_host: false,
            adts: BTreeSet::new(),
        };
        for ty in params
            .iter()
            .map(|param| &param.ty)
            .chain(body.locals.iter().map(|local| &local.ty))
            .chain([&function.output])
        {
            facts.note(ty);
        }
        Some(facts)
    }

    /// Notes what `ty` holds, as `holds` walks it for a value bound to the main thread.
    fn note(&mut self, ty: &Type) {
        match ty {
            Type::Adt(symbol, arguments, _) => {
                self.adts.insert(*symbol);
                arguments.iter().for_each(|argument| self.note(argument));
            }
            Type::Std(_, arguments) => arguments.iter().for_each(|argument| self.note(argument)),
            Type::Tuple(fields) => fields.iter().for_each(|field| self.note(field)),
            Type::Array { element, .. } | Type::Slice(element) => self.note(element),
            Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
                self.note(pointee)
            }
            Type::Host(host) => {
                self.bound_host |= bound_host(host);
                host.arguments()
                    .iter()
                    .for_each(|argument| self.note(argument));
            }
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
            | Type::Float(_) => {}
        }
    }

    /// Whether the body is the main actor's whatever else is, `bound` the types bound there.
    fn itself(&self, bound: &BTreeSet<SymbolId>) -> bool {
        self.calls_main || self.bound_host || self.adts.iter().any(|adt| bound.contains(adt))
    }

    pub(super) fn node<'ir>(
        &self,
        symbol: SymbolId,
        kind: NodeKind<'ir>,
        bound: &BTreeSet<SymbolId>,
    ) -> Node<'ir> {
        Node {
            symbol,
            kind,
            itself: self.itself(bound),
            named: self.named.clone(),
            asked: self.asked.clone(),
        }
    }

    pub(super) fn digest(&self, bound: &BTreeSet<SymbolId>) -> BodyDigest {
        BodyDigest {
            named: self.named.clone(),
            asked: self.asked.clone(),
            itself: self.itself(bound),
        }
    }
}
