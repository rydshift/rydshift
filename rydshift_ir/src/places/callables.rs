//! Which callable an expression is, where the body it is in says so: what generic code calls with
//! values that have no place is refused only where that callable reads one.

use crate::body::{Body, Statement};
use crate::call::{CallItem, TraitId};
use crate::expression::{Expression, ExpressionKind};
use crate::generics::{GenericParam, GenericParamKind, Generics, TraitRef};
use crate::item::Param;
use crate::pattern::Pattern;
use crate::std_item::StdTrait;
use crate::symbol::{LocalId, SpanId, SymbolId};
use crate::types::Type;
use crate::walk_ref::visit_expression;

use super::Addresses;
use super::kept::KeptReferences;
use super::parameters::{Parameter, Use};

/// A callable a body names.
#[derive(Clone, Copy, Debug)]
enum Callable<'ir> {
    /// A closure, by its parameters.
    Closure(&'ir [Param]),
    /// A function of the crate's or of one it links.
    Function(SymbolId),
    /// What a local holds that no `let` of the body made: a parameter, or a part of a value.
    Held(LocalId),
}

/// The item whose body calls callables and hands them on.
#[derive(Clone, Debug)]
pub struct Enclosing<'ir> {
    pub item: SymbolId,
    pub params: &'ir [Param],
    pub body: &'ir Body,
    /// The bounds in scope, which say what a callable of a type parameter takes.
    pub bounds: Vec<&'ir TraitRef>,
    /// Whether it is a trait's method, which calls that name none of its impls reach.
    pub through_trait: bool,
}

impl<'ir> Enclosing<'ir> {
    /// What `callable`, called or handed on in the body, is handed at `position` where it is
    /// called. None where the body does not say which callable it is.
    pub fn called_parameter(&self, callable: &Expression, position: usize) -> Option<Parameter> {
        match named_callable(self.body, callable)? {
            Callable::Closure(params) => params.get(position).map(|param| Parameter::Closure {
                item: self.item,
                local: param.local,
            }),
            Callable::Function(function) => Some(Parameter::Function { function, position }),
            Callable::Held(local) => self
                .params
                .iter()
                .position(|param| param.local == local)
                .map(|position| Parameter::Function {
                    function: self.item,
                    position,
                }),
        }
    }

    /// The types of what `callable` is called with, where it is a callable.
    pub fn callable_params(&self, callable: &Type) -> Option<Vec<Type>> {
        match callable.peel_references() {
            Type::Function { params, .. } => Some(params.to_vec()),
            parameter @ Type::Parameter(_) => bound_params(self.bounds.iter().copied(), parameter),
            _ => None,
        }
    }

    /// `callable`, which takes `params`, is handed on at `span` as `receiving` says: what it is
    /// called with there goes where its own parameters say. An island calls one it is not handed as a
    /// value of a type parameter with values of no place, and so does code that holds what it calls it with as a value of a type parameter,
    /// until that keeps its place. `addressed` says which types' references keep theirs.
    pub fn hand(
        &self,
        receiving: &Receiving,
        (callable, params): (&Expression, &[Type]),
        span: SpanId,
        addressed: &dyn Fn(&Type) -> bool,
        addresses: &mut Addresses,
    ) {
        for (position, param) in params.iter().enumerate() {
            let Type::Reference {
                mutable: false,
                pointee,
            } = param
            else {
                continue;
            };
            if !addressed(pointee) {
                continue;
            }
            let used = Use {
                pointee: pointee.as_ref().clone(),
                span,
                to: self.called_parameter(callable, position),
            };
            let declared = receiving
                .declared
                .as_ref()
                .and_then(|declared| declared.get(position));
            let named = receiving.parameter.is_some();
            let valued = match declared {
                Some(Type::Reference { pointee, .. }) if named && !addressed(pointee) => {
                    Some(pointee)
                }
                Some(_) | None => None,
            };
            // A trait's method that declares no reference there is handed what its caller holds.
            let unplaced = !named
                && !matches!(declared, Some(declared) if !matches!(declared, Type::Reference { .. }));
            if let Some(holder) = valued {
                addresses.through(holder.as_ref().clone(), pointee.as_ref().clone());
            }
            // An island says where what it lends such a callable lies (`Handed::Placed`).
            let lies = matches!(declared, Some(Type::Reference { mutable: false, pointee })
                if !pointee.mentions_parameters() && !matches!(**pointee, Type::TraitObject(_)));
            let copied = receiving.copies && !lies;
            if copied || valued.is_some() || unplaced {
                addresses.refuse(used.clone());
            }
            if let Some(parameter) = receiving.parameter {
                addresses.parameter(parameter, vec![used]);
            }
        }
    }

    /// What each closure of the body does with the places it is handed, as `kept` followed them. A
    /// callable a trait's method is handed was refused, where it reads one, where it was handed.
    pub fn closure_uses(&self, kept: &KeptReferences) -> Vec<(Parameter, Vec<Use>)> {
        let mut found: Vec<(Parameter, Vec<Use>)> = self
            .params
            .iter()
            .enumerate()
            .filter(|(_, param)| self.through_trait && self.callable_params(&param.ty).is_some())
            .map(|(position, _)| {
                let parameter = Parameter::Function {
                    function: self.item,
                    position,
                };
                (parameter, Vec::new())
            })
            .collect();
        visit_expression(&self.body.value, &mut |expression| {
            let ExpressionKind::Closure { params, .. } = &expression.kind else {
                return;
            };
            for param in params {
                let mut uses = kept.uses_from(param.local);
                for (local, _) in param.pattern.iter().flat_map(Pattern::bound_locals) {
                    uses.extend(kept.uses_from(local));
                }
                let parameter = Parameter::Closure {
                    item: self.item,
                    local: param.local,
                };
                found.push((parameter, uses));
            }
        });
        found
    }
}

/// What takes a callable it is handed.
#[derive(Clone, Debug)]
pub struct Receiving {
    /// `None` for a trait's method, which any impl may be: it may call it with values of no place
    /// where its trait declares references, or where what that declares is not known.
    pub parameter: Option<Parameter>,
    /// What it declares the callable is called with, where that is a type parameter's.
    pub declared: Option<Vec<Type>>,
    /// Whether it is an island's, which calls the callable with copies of what it lends.
    pub copies: bool,
}

/// What a callable of the type parameter `callable` is called with, as the function trait among
/// `bounds` it is bound by says.
pub fn bound_params<'bound>(
    bounds: impl IntoIterator<Item = &'bound TraitRef>,
    callable: &Type,
) -> Option<Vec<Type>> {
    let bound = bounds.into_iter().find(|bound| {
        bound.self_ty == *callable
            && matches!(
                bound.trait_id,
                TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
            )
    })?;
    Some(match bound.types().next() {
        Some(Type::Tuple(params)) => params.to_vec(),
        Some(Type::Unit) | None => Vec::new(),
        Some(param) => vec![param.clone()],
    })
}

/// Each type parameter of a function of `generics`, its owner's and its own, that a bound names a
/// shared reference to, inside what it bounds: an iterator's item, or what a callable takes or
/// gives. Each is given with its position among the function's type arguments.
pub fn referred_in_bounds<'generics>(
    generics: &[&'generics Generics],
) -> Vec<(usize, &'generics GenericParam)> {
    let mut referred = Vec::new();
    for generics in generics {
        let bound = generics.bounds.iter().flat_map(TraitRef::types);
        let fixed = generics.projections.iter().map(|equality| &equality.value);
        for ty in bound.chain(fixed) {
            ty.shared_pointees(&mut referred);
        }
    }
    generics
        .iter()
        .flat_map(|generics| &generics.params)
        .filter(|param| matches!(param.kind, GenericParamKind::Type))
        .enumerate()
        .filter(|(_, param)| referred.contains(&Type::Parameter(param.id.clone())))
        .collect()
}

/// The callable `expression` is or borrows in `body`. None where neither the body nor a local of it
/// names one, as for one a field holds or a call gives.
fn named_callable<'ir>(body: &'ir Body, expression: &'ir Expression) -> Option<Callable<'ir>> {
    match &expression.unscoped().kind {
        ExpressionKind::Closure { params, .. } => Some(Callable::Closure(params)),
        ExpressionKind::Function(call) => match call.item {
            CallItem::Function(symbol) => Some(Callable::Function(symbol)),
            CallItem::Std(_) | CallItem::Host(_) | CallItem::TraitMethod { .. } => None,
        },
        ExpressionKind::Borrow { place, .. } => named_callable(body, place),
        ExpressionKind::Coerce { operand, .. }
        | ExpressionKind::Copy { operand, .. }
        | ExpressionKind::Deref(operand)
        | ExpressionKind::Temporary { value: operand, .. } => named_callable(body, operand),
        ExpressionKind::Local(local) => match bound_to(body, *local) {
            Some(made) => named_callable(body, made),
            None => Some(Callable::Held(*local)),
        },
        _ => None,
    }
}

/// Whether a call of generic code that gives `output` and is handed `arguments` may hand back a
/// reference to `pointee` that is nested in one: in what it gives, or in what one lends to change.
pub fn carried_back(pointee: &Type, output: &Type, arguments: &[Expression]) -> bool {
    let mut carried = Vec::new();
    output.shared_pointees(&mut carried);
    let mut changed = Vec::new();
    for argument in arguments {
        argument.ty.mutable_pointees(&mut changed);
    }
    for changed in &changed {
        changed.shared_pointees(&mut carried);
    }
    carried.contains(pointee)
}

/// What the `let` that binds `local` alone gives it. Whatever a variable of a closure is assigned
/// is the same closure, whose type no other has.
fn bound_to(body: &Body, local: LocalId) -> Option<&Expression> {
    let mut found = None;
    visit_expression(&body.value, &mut |expression| {
        let ExpressionKind::Block(block) = &expression.kind else {
            return;
        };
        for statement in &block.statements {
            if let Statement::Let {
                pattern: Pattern::Binding { local: bound, .. },
                initializer: Some(value),
                ..
            } = statement
                && *bound == local
            {
                found = Some(value.as_ref());
            }
        }
    });
    found
}
