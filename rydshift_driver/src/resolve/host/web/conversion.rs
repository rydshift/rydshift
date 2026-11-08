//! How a value of a Rust type crosses to the platform and back, read off rustc's type where a
//! host binding is called.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, GenericArgsRef, IntTy, Ty, TyKind, UintTy};
use rustc_span::Span;
use rydshift_ir::host::CallbackKind;
use rydshift_ir::host::web::{Conversion, Exceptions};
use rydshift_ir::std_item::StdType;

use crate::resolve::Resolver;
use crate::resolve::host::attribute::{HostItem, HostTypeKind, WebItem};
use crate::resolve::paths::std_path;

impl<'tcx> Resolver<'tcx> {
    /// How a value of `ty` crosses, or `None` once it is reported that it cannot.
    pub(in crate::resolve) fn conversion(&self, ty: Ty<'tcx>, span: Span) -> Option<Conversion> {
        self.converted(ty, span, &mut Vec::new())
    }

    pub(super) fn converted(
        &self,
        ty: Ty<'tcx>,
        span: Span,
        within: &mut Vec<DefId>,
    ) -> Option<Conversion> {
        let ty = self.normalized(ty);
        Some(match ty.kind() {
            TyKind::Tuple(fields) if fields.is_empty() => Conversion::Unit,
            TyKind::Bool | TyKind::Float(_) | TyKind::Str => Conversion::Same,
            TyKind::Int(IntTy::I64) => Conversion::Wide { signed: true },
            TyKind::Uint(UintTy::U64) => Conversion::Wide { signed: false },
            TyKind::Int(IntTy::I128) => Conversion::Bigint { signed: true },
            TyKind::Uint(UintTy::U128) => Conversion::Bigint { signed: false },
            TyKind::Tuple(fields) => Conversion::Tuple(
                fields
                    .iter()
                    .map(|field| self.converted(field, span, within))
                    .collect::<Option<_>>()?,
            ),
            TyKind::Char => Conversion::Char,
            TyKind::Int(_) | TyKind::Uint(_) => Conversion::Same,
            TyKind::Ref(_, pointee, ty::Mutability::Not) => {
                self.converted(*pointee, span, within)?
            }
            TyKind::Slice(element) => return self.sequence_of(*element, span, within),
            TyKind::Array(element, _) => {
                Conversion::Sequence(Box::new(self.converted(*element, span, within)?))
            }
            TyKind::Adt(adt, args) => {
                return self.adt_conversion(adt.did(), args, ty, span, within);
            }
            TyKind::Param(_) | TyKind::Alias(..) if self.is_handle(ty) => Conversion::Same,
            _ => return self.crosses_not(ty, span),
        })
    }

    fn adt_conversion(
        &self,
        did: DefId,
        args: GenericArgsRef<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
        within: &mut Vec<DefId>,
    ) -> Option<Conversion> {
        if within.contains(&did) {
            return Some(Conversion::Recurse(self.symbol_of(did)?));
        }
        if let Some(item) = self.host_item(did) {
            within.push(did);
            let converted = self.host_adt_conversion(item, did, args, ty, span, within);
            let _done = within.pop();
            let converted = converted?;
            if matches!(converted, Conversion::Same) {
                return Some(converted);
            }
            let adt = self.symbol_of(did)?;
            return Some(if conversion_recurses(&converted, adt) {
                Conversion::Recursive {
                    adt,
                    value: Box::new(converted),
                }
            } else {
                converted
            });
        }
        if self.is_user(did) {
            return self.crosses_not(ty, span);
        }
        let first = args.types().next();
        match (StdType::parse(&std_path(self.tcx, did)), first) {
            (Some(StdType::String), _) => Some(Conversion::Same),
            (Some(StdType::Option), Some(inner)) => {
                let inner = self.converted(inner, span, within)?;
                if matches!(inner, Conversion::Optional(_) | Conversion::Unit) {
                    // `Option` of a value that may itself be absent is held as `Some`, which
                    // the platform's `null` cannot stand for.
                    return self.crosses_not(ty, span);
                }
                Some(Conversion::Optional(Box::new(inner)))
            }
            (Some(StdType::Vec), Some(element)) => self.sequence_of(element, span, within),
            (Some(StdType::Box), Some(held)) => match held.kind() {
                TyKind::Dynamic(predicates, ..) => self.callback(predicates, ty, span, within),
                _ => self.converted(held, span, within),
            },
            _ => self.crosses_not(ty, span),
        }
    }

    /// What a sequence of `element` crosses as: bytes, a record of pairs of a string and a
    /// value, or an array.
    fn sequence_of(
        &self,
        element: Ty<'tcx>,
        span: Span,
        within: &mut Vec<DefId>,
    ) -> Option<Conversion> {
        let element = self.normalized(element);
        if matches!(element.kind(), TyKind::Uint(UintTy::U8)) {
            return Some(Conversion::Bytes);
        }
        if let TyKind::Tuple(fields) = element.kind()
            && let [key, value] = fields.as_slice()
            && self.is_text(*key)
        {
            return Some(Conversion::Record(Box::new(
                self.converted(*value, span, within)?,
            )));
        }
        Some(Conversion::Sequence(Box::new(
            self.converted(element, span, within)?,
        )))
    }

    /// Whether `ty` is text: `&str` or `String`.
    fn is_text(&self, ty: Ty<'tcx>) -> bool {
        match self.normalized(ty).kind() {
            TyKind::Ref(_, pointee, ty::Mutability::Not) => pointee.is_str(),
            TyKind::Adt(adt, _) => {
                StdType::parse(&std_path(self.tcx, adt.did())) == Some(StdType::String)
            }
            _ => false,
        }
    }

    /// `Box<dyn FnMut(A) -> R>`: a closure the platform calls.
    fn callback(
        &self,
        predicates: &'tcx ty::List<ty::Binder<'tcx, ty::ExistentialPredicate<'tcx>>>,
        ty: Ty<'tcx>,
        span: Span,
        within: &mut Vec<DefId>,
    ) -> Option<Conversion> {
        let principal = predicates.principal()?;
        let principal = self.tcx.instantiate_bound_regions_with_erased(principal);
        let kind = match self.tcx.fn_trait_kind_from_def_id(principal.def_id) {
            Some(ty::ClosureKind::Fn) => CallbackKind::Shared,
            Some(ty::ClosureKind::FnMut) => CallbackKind::Exclusive,
            Some(ty::ClosureKind::FnOnce) => CallbackKind::Once,
            None => return self.crosses_not(ty, span),
        };
        let Some(TyKind::Tuple(inputs)) = principal.args.types().next().map(Ty::kind) else {
            return self.crosses_not(ty, span);
        };
        // `dyn FnMut(A)` always says its output, `()` when it writes none.
        let Some(output) = predicates.projection_bounds().find_map(|projection| {
            self.tcx
                .instantiate_bound_regions_with_erased(projection)
                .term
                .as_type()
        }) else {
            return self.crosses_not(ty, span);
        };
        let mut arguments = Vec::new();
        for input in *inputs {
            let argument = self.converted(input, span, within)?;
            if let Some(fault) = unreceivable(&argument) {
                self.error(span, fault.message(input));
                return None;
            }
            arguments.push(argument);
        }
        Some(Conversion::Callback {
            kind,
            arguments,
            output: Box::new(self.converted(output, span, within)?),
        })
    }

    /// What `ty` gives where a binding that throws or rejects returns `Result<T, ty>`.
    pub(in crate::resolve) fn exceptions(&self, ty: Ty<'tcx>, span: Span) -> Option<Exceptions> {
        let TyKind::Adt(adt, _) = self.normalized(ty).kind() else {
            return self.not_exceptions(ty, span);
        };
        match self.host_item(adt.did()) {
            Some(HostItem::Web(WebItem::Type(HostTypeKind::Value))) => Some(Exceptions::Any),
            Some(HostItem::Rejected) => None,
            Some(HostItem::Web(WebItem::Exception(test))) => Some(Exceptions::One {
                adt: self.symbol_of(adt.did())?,
                test,
            }),
            Some(HostItem::Web(WebItem::Exceptions)) => {
                let mut variants = Vec::new();
                for variant in adt.variants() {
                    match (self.host_item(variant.def_id), variant.fields.len()) {
                        (Some(HostItem::Web(WebItem::Exception(test))), 1) => variants.push(test),
                        (Some(HostItem::Rejected), _) => return None,
                        _ => {
                            self.error(
                                self.tcx.def_span(variant.def_id),
                                "rydshift: a variant of exceptions holds the exception and says how it is told: `rydshift_tool::web(dom_exception = \"..\")` or `error`",
                            );
                            return None;
                        }
                    }
                }
                Some(Exceptions::Several {
                    adt: self.symbol_of(adt.did())?,
                    variants,
                })
            }
            _ => self.not_exceptions(ty, span),
        }
    }

    fn not_exceptions<T>(&self, ty: Ty<'tcx>, span: Span) -> Option<T> {
        self.error(
            span,
            format!("rydshift: `{ty}` is not what a binding that throws gives: exceptions, one exception or `JsError`"),
        );
        None
    }

    /// Whether `ty` is bounded by a trait only host types implement.
    fn is_handle(&self, ty: Ty<'tcx>) -> bool {
        self.typing_env()
            .param_env
            .caller_bounds()
            .filter_map(|clause| clause.as_trait_clause())
            .any(|clause| {
                let clause = self.tcx.instantiate_bound_regions_with_erased(clause);
                clause.self_ty() == ty
                    && matches!(
                        self.host_item(clause.def_id()),
                        Some(HostItem::Web(WebItem::Handles))
                    )
            })
    }
}

/// What a value the platform gives cannot hold.
pub(super) enum Unreceivable {
    /// A union with members WebIDL calls indistinguishable: nothing in a value tells which it
    /// is.
    Indistinguishable,
}

/// Whether `conversion` refers back to `target`.
fn conversion_recurses(conversion: &Conversion, target: rydshift_ir::symbol::SymbolId) -> bool {
    match conversion {
        Conversion::Recurse(adt) => *adt == target,
        Conversion::Recursive { value, .. }
        | Conversion::Optional(value)
        | Conversion::Sequence(value)
        | Conversion::Record(value)
        | Conversion::Attempt { value, .. }
        | Conversion::Promise { value, .. }
        | Conversion::Detected { value, .. } => conversion_recurses(value, target),
        Conversion::Dictionary { members, .. } => members
            .iter()
            .any(|member| conversion_recurses(&member.conversion, target)),
        Conversion::Union { variants, .. } => variants
            .iter()
            .any(|variant| conversion_recurses(&variant.conversion, target)),
        Conversion::Arguments { fields, .. } | Conversion::Tuple(fields) => fields
            .iter()
            .any(|field| conversion_recurses(field, target)),
        Conversion::Callback {
            arguments, output, ..
        } => {
            arguments
                .iter()
                .any(|argument| conversion_recurses(argument, target))
                || conversion_recurses(output, target)
        }
        Conversion::Same
        | Conversion::Char
        | Conversion::Unit
        | Conversion::Wide { .. }
        | Conversion::Bigint { .. }
        | Conversion::Bytes
        | Conversion::Enumeration { .. }
        | Conversion::Present { .. }
        | Conversion::Token(_)
        | Conversion::Future
        | Conversion::Entry(_) => false,
    }
}

impl Unreceivable {
    /// What the platform gives a value of `ty` with this in it.
    pub(super) fn message(&self, ty: impl std::fmt::Display) -> String {
        match self {
            Unreceivable::Indistinguishable => format!(
                "rydshift: the platform gives `{ty}`, which holds a union with members WebIDL calls indistinguishable, and nothing in its value tells which it is"
            ),
        }
    }
}

/// What a value the platform gives, converted by `conversion`, holds that it cannot.
pub(super) fn unreceivable(conversion: &Conversion) -> Option<Unreceivable> {
    match conversion {
        Conversion::Union { variants, .. } => {
            for (index, variant) in variants.iter().enumerate() {
                if variants.iter().skip(index.saturating_add(1)).any(|other| {
                    variant
                        .tests
                        .iter()
                        .any(|test| other.tests.iter().any(|then| test.overlaps(then)))
                }) {
                    return Some(Unreceivable::Indistinguishable);
                }
            }
            variants
                .iter()
                .find_map(|variant| unreceivable(&variant.conversion))
        }
        Conversion::Optional(inner) | Conversion::Sequence(inner) | Conversion::Record(inner) => {
            unreceivable(inner)
        }
        Conversion::Recursive { value, .. } => unreceivable(value),
        Conversion::Dictionary { members, .. } => members
            .iter()
            .find_map(|member| unreceivable(&member.conversion)),
        Conversion::Arguments { fields, .. } | Conversion::Tuple(fields) => {
            fields.iter().find_map(unreceivable)
        }
        Conversion::Attempt { value, .. }
        | Conversion::Promise { value, .. }
        | Conversion::Detected { value, .. } => unreceivable(value),
        Conversion::Callback { .. } | Conversion::Entry(_) | Conversion::Recurse(_) => None,
        Conversion::Same
        | Conversion::Char
        | Conversion::Unit
        | Conversion::Wide { .. }
        | Conversion::Bigint { .. }
        | Conversion::Bytes
        | Conversion::Enumeration { .. }
        | Conversion::Present { .. }
        | Conversion::Token(_)
        | Conversion::Future => None,
    }
}

/// Whether `conversion` is, or holds, an operation's arguments.
pub(super) fn holds_arguments(conversion: &Conversion) -> bool {
    match conversion {
        Conversion::Arguments { .. } => true,
        Conversion::Optional(inner) | Conversion::Sequence(inner) | Conversion::Record(inner) => {
            holds_arguments(inner)
        }
        Conversion::Recursive { value, .. } => holds_arguments(value),
        Conversion::Dictionary { members, .. } => members
            .iter()
            .any(|member| holds_arguments(&member.conversion)),
        Conversion::Union { variants, .. } => variants
            .iter()
            .any(|variant| holds_arguments(&variant.conversion)),
        Conversion::Attempt { value, .. }
        | Conversion::Promise { value, .. }
        | Conversion::Detected { value, .. } => holds_arguments(value),
        Conversion::Callback {
            arguments, output, ..
        } => arguments.iter().any(holds_arguments) || holds_arguments(output),
        Conversion::Tuple(parts) => parts.iter().any(holds_arguments),
        Conversion::Same
        | Conversion::Char
        | Conversion::Unit
        | Conversion::Wide { .. }
        | Conversion::Bigint { .. }
        | Conversion::Bytes
        | Conversion::Enumeration { .. }
        | Conversion::Present { .. }
        | Conversion::Future
        | Conversion::Token(_)
        | Conversion::Entry(_)
        | Conversion::Recurse(_) => false,
    }
}

/// Whether an arguments struct can be flattened recursively into one operation call.
pub(super) fn flattenable_arguments(conversion: &Conversion) -> bool {
    let Conversion::Arguments { fields, .. } = conversion else {
        return false;
    };
    fields.iter().all(|field| match field {
        Conversion::Arguments { .. } => flattenable_arguments(field),
        other => !holds_arguments(other),
    })
}
