//! How a value of a Rust type crosses to the platform and back, read off rustc's type where a
//! host binding is called.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, GenericArgsRef, IntTy, Ty, TyKind, UintTy, Unnormalized};
use rustc_span::Span;
use rydshift_ir::host::CallbackKind;
use rydshift_ir::host::web::{Conversion, Exceptions};
use rydshift_ir::std_item::StdType;

use crate::resolve::Resolver;
use crate::resolve::host::attribute::{HostItem, HostTypeKind};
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
            TyKind::Int(IntTy::I128) | TyKind::Uint(UintTy::U128) | TyKind::Char => {
                return self.crosses_not(ty, span);
            }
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
            self.error(
                span,
                format!(
                    "rydshift: `{}` holds itself, and no value of the platform is converted to it",
                    self.tcx.def_path_str(did)
                ),
            );
            return None;
        }
        if let Some(item) = self.host_item(did) {
            within.push(did);
            let converted = self.host_adt_conversion(item, did, args, ty, span, within);
            let _done = within.pop();
            return converted;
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
            // What the platform hands a callback is typed only by the closure: a dictionary
            // it hands over is an object of no declared shape.
            if takes_dictionary(&argument) {
                self.error(
                    span,
                    format!("rydshift: a closure the platform calls cannot take `{input}`, which holds a dictionary"),
                );
                return None;
            }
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
            Some(HostItem::Type(HostTypeKind::Value)) => Some(Exceptions::Any),
            Some(HostItem::Rejected) => None,
            Some(HostItem::Exception(test)) => Some(Exceptions::One {
                adt: self.symbol_of(adt.did())?,
                test,
            }),
            Some(HostItem::Exceptions) => {
                let mut variants = Vec::new();
                for variant in adt.variants() {
                    match (self.host_item(variant.def_id), variant.fields.len()) {
                        (Some(HostItem::Exception(test)), 1) => variants.push(test),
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
                    && matches!(self.host_item(clause.def_id()), Some(HostItem::Handles))
            })
    }

    pub(super) fn normalized(&self, ty: Ty<'tcx>) -> Ty<'tcx> {
        self.tcx
            .try_normalize_erasing_regions(self.typing_env(), Unnormalized::new_wip(ty))
            .unwrap_or(ty)
    }

    pub(super) fn crosses_not<T>(&self, ty: Ty<'tcx>, span: Span) -> Option<T> {
        self.error(
            span,
            format!("rydshift: a value of `{ty}` does not cross to the platform"),
        );
        None
    }
}

/// Whether a value converted by `conversion` is, or holds, a dictionary.
fn takes_dictionary(conversion: &Conversion) -> bool {
    match conversion {
        Conversion::Dictionary { .. } => true,
        Conversion::Optional(inner) | Conversion::Sequence(inner) | Conversion::Record(inner) => {
            takes_dictionary(inner)
        }
        Conversion::Union { variants, .. } => variants
            .iter()
            .any(|variant| takes_dictionary(&variant.conversion)),
        Conversion::Detected { value, .. } => takes_dictionary(value),
        Conversion::Arguments { fields, .. } => fields.iter().any(takes_dictionary),
        Conversion::Same
        | Conversion::Unit
        | Conversion::Wide { .. }
        | Conversion::Bytes
        | Conversion::Enumeration { .. }
        | Conversion::Callback { .. }
        | Conversion::Attempt { .. }
        | Conversion::Promise { .. }
        | Conversion::Present { .. }
        | Conversion::Future
        | Conversion::Token
        | Conversion::Entry(_) => false,
    }
}

/// What a value the platform gives cannot hold.
pub(super) enum Unreceivable {
    /// A union with a variant that cannot be told apart: one only handed to the platform.
    Untold,
    /// A closure: a function of the platform's is a host function value.
    Closure,
    /// A feature's token, which detection makes.
    Token,
}

impl Unreceivable {
    /// What the platform gives a value of `ty` with this in it.
    pub(super) fn message(&self, ty: impl std::fmt::Display) -> String {
        match self {
            Unreceivable::Untold => format!(
                "rydshift: the platform gives `{ty}`, which holds a union with a variant that cannot be told apart"
            ),
            Unreceivable::Closure => format!(
                "rydshift: the platform gives `{ty}`, which holds a closure: a function of the platform's is a host function"
            ),
            Unreceivable::Token => format!(
                "rydshift: the platform gives `{ty}`, which holds a feature's token: only detection makes one"
            ),
        }
    }
}

/// What a value the platform gives, converted by `conversion`, holds that it cannot.
pub(super) fn unreceivable(conversion: &Conversion) -> Option<Unreceivable> {
    match conversion {
        Conversion::Union { variants, .. } => {
            variants.iter().find_map(|variant| match variant.test {
                None => Some(Unreceivable::Untold),
                Some(_) => unreceivable(&variant.conversion),
            })
        }
        Conversion::Optional(inner) | Conversion::Sequence(inner) | Conversion::Record(inner) => {
            unreceivable(inner)
        }
        Conversion::Dictionary { members, .. } => members
            .iter()
            .find_map(|member| unreceivable(&member.conversion)),
        Conversion::Arguments { fields, .. } => fields.iter().find_map(unreceivable),
        Conversion::Attempt { value, .. }
        | Conversion::Promise { value, .. }
        | Conversion::Detected { value, .. } => unreceivable(value),
        Conversion::Callback { .. } => Some(Unreceivable::Closure),
        Conversion::Token => Some(Unreceivable::Token),
        Conversion::Entry(_) => Some(Unreceivable::Closure),
        Conversion::Same
        | Conversion::Unit
        | Conversion::Wide { .. }
        | Conversion::Bytes
        | Conversion::Enumeration { .. }
        | Conversion::Present { .. }
        | Conversion::Future => None,
    }
}

/// Whether a value handed to the platform, converted by `conversion`, holds a feature's token
/// inside it: a token a binding takes is checked by rustc and never handed over.
pub(super) fn holds_token(conversion: &Conversion) -> bool {
    match conversion {
        Conversion::Token => true,
        Conversion::Entry(_) => false,
        Conversion::Optional(inner) | Conversion::Sequence(inner) | Conversion::Record(inner) => {
            holds_token(inner)
        }
        Conversion::Dictionary { members, .. } => {
            members.iter().any(|member| holds_token(&member.conversion))
        }
        Conversion::Union { variants, .. } => variants
            .iter()
            .any(|variant| holds_token(&variant.conversion)),
        Conversion::Detected { value, .. } => holds_token(value),
        Conversion::Arguments { fields, .. } => fields.iter().any(holds_token),
        Conversion::Same
        | Conversion::Unit
        | Conversion::Wide { .. }
        | Conversion::Bytes
        | Conversion::Enumeration { .. }
        | Conversion::Callback { .. }
        | Conversion::Attempt { .. }
        | Conversion::Promise { .. }
        | Conversion::Present { .. }
        | Conversion::Future => false,
    }
}

/// Whether `conversion` is, or holds, an operation's arguments.
pub(super) fn holds_arguments(conversion: &Conversion) -> bool {
    match conversion {
        Conversion::Arguments { .. } => true,
        Conversion::Optional(inner) | Conversion::Sequence(inner) | Conversion::Record(inner) => {
            holds_arguments(inner)
        }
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
        Conversion::Same
        | Conversion::Unit
        | Conversion::Wide { .. }
        | Conversion::Bytes
        | Conversion::Enumeration { .. }
        | Conversion::Present { .. }
        | Conversion::Future
        | Conversion::Token
        | Conversion::Entry(_) => false,
    }
}
