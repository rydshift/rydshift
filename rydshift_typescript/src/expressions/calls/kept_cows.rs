//! A `Cow` handed to code of the crate generic over what it borrows, where that code keeps where
//! what its `Cow` borrows lies: a slice is handed placed where its elements lie, which generic code
//! reads its address by. Code that keeps none where the caller's `Cow` does, an impl of a trait for
//! every `Cow`, is noted as code that must, which the crate's next generation makes it.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::Generics;
use rydshift_ir::item::{Function, Item};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{Ty, Type};

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::types::RuntimeType;
use super::super::addressed::signatures::Slot;

/// What a `Cow` held by value, of `ty`, borrows and what owns one.
pub(super) fn cow_parts(ty: &Type) -> Option<(&Type, &Type)> {
    let Type::Std(StdType::Cow, parts) = ty else {
        return None;
    };
    let [borrowed, owned] = parts.as_slice() else {
        return None;
    };
    Some((borrowed, owned))
}

/// The same of a `Cow` held by value or behind a shared reference, as a method's `&self` is.
fn lent_cow_parts(ty: &Type) -> Option<(&Type, &Type)> {
    if let Type::Reference {
        mutable: false,
        pointee,
    } = ty
    {
        cow_parts(pointee)
    } else {
        cow_parts(ty)
    }
}

/// The type parameter a `Cow` of `ty`, by value or behind a shared reference, borrows, where it
/// borrows one.
fn cow_param(ty: &Type) -> Option<&Type> {
    let (param, _) = lent_cow_parts(ty)?;
    matches!(param, Type::Parameter(_)).then_some(param)
}

/// Whether `ty`, by value or behind a shared reference, is one of the parameters `generics`
/// declares, which `Self` is none of.
fn own_value(generics: &Generics, ty: &Type) -> bool {
    let value = if let Type::Reference {
        mutable: false,
        pointee,
    } = ty
    {
        pointee.as_ref()
    } else {
        ty
    };
    matches!(value, Type::Parameter(parameter)
        if generics.params.iter().any(|param| param.id == *parameter))
}

/// What a call has `declared`, a type parameter's value or a shared reference to one, at as
/// `handed`, the value generic code holds where it takes the reference as the value, given with
/// the type parameter.
fn witnessed_value<'ty>(declared: &'ty Type, handed: &'ty Type) -> Option<(&'ty Type, &'ty Type)> {
    let (generic, instantiated) = if let (
        Type::Reference {
            mutable: false,
            pointee: generic,
        },
        Type::Reference {
            mutable: false,
            pointee: instantiated,
        },
    ) = (declared, handed)
    {
        (generic.as_ref(), instantiated.as_ref())
    } else {
        (declared, handed)
    };
    matches!(generic, Type::Parameter(_)).then_some((generic, instantiated))
}

impl<'a> TsCodegen<'_, 'a> {
    /// `param` is noted as a type parameter whose code must keep where what its `Cow` borrows lies.
    fn keep_cow_param(&self, param: &Type) {
        self.addresses
            .borrow_mut()
            .through(param.clone(), param.clone());
    }

    /// `value`, a `Cow` of `handed` lowered, as `function` takes it at `site`, the call's span and
    /// the argument's position, where it declares it `declared`. One handed as its `Ref`, as `kept`
    /// says, is handed as it is.
    pub(in crate::expressions) fn handed_kept_cow(
        &self,
        value: JsExpression<'a>,
        function: &Function,
        (declared, handed): (&Type, &Type),
        kept: bool,
        site: (SpanId, usize),
    ) -> JsExpression<'a> {
        if function.symbol.krate != self.krate.key {
            return value;
        }
        // The method of an impl of a trait is noted as one that must keep the place, as a call
        // through the trait notes it.
        let of_impl = matches!(self.index.item_of(function.symbol),
            Some(Item::Impl(implementation)) if implementation.trait_ref.is_some());
        if of_impl {
            return self.kept_self_cow(value, declared, handed, kept, site);
        }
        if kept || !cow_param(declared).is_some_and(|param| self.addressed_pointee(param)) {
            return value;
        }
        self.crossed_to_kept(value, handed, site)
    }

    /// `value`, a `Cow` of `handed` lowered, handed at `site` to the method of an impl of the
    /// crate's that declares it `declared`, a `Cow` of one of the impl's type parameters or a
    /// shared reference to one: as the impl takes it where it keeps where what its `Cow` borrows
    /// lies, and the impl noted as one that must where the caller's `Cow` does.
    pub(in crate::expressions) fn kept_self_cow(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        handed: &Type,
        kept: bool,
        site: (SpanId, usize),
    ) -> JsExpression<'a> {
        let Some(param) = cow_param(declared) else {
            return value;
        };
        if kept {
            return value;
        }
        if self.addressed_pointee(param) {
            return self.crossed_to_kept(value, handed, site);
        }
        if lent_cow_parts(handed).is_some_and(|(borrowed, _)| self.addressed.own().holds(borrowed))
        {
            self.keep_cow_param(param);
        }
        value
    }

    /// `value`, a `Cow` of `handed` lowered, as code whose `Cow` keeps where what it borrows lies
    /// holds it: a slice placed where its first element lies, laid out as the driver gives at the
    /// call's span and the argument's position, and any other as it is, a `Ref` or an object, which
    /// lies in itself. Where the caller is itself generic over what its `Cow` borrows, it is noted
    /// as code that must keep the place too.
    fn crossed_to_kept(
        &self,
        value: JsExpression<'a>,
        handed: &Type,
        (span, position): (SpanId, usize),
    ) -> JsExpression<'a> {
        let Some((borrowed, _)) = lent_cow_parts(handed) else {
            return value;
        };
        if matches!(borrowed, Type::Parameter(_)) && !self.addressed_pointee(borrowed) {
            self.keep_cow_param(borrowed);
        }
        if !matches!(borrowed, Type::Slice(_)) {
            return value;
        }
        let laid = self
            .body
            .get()
            .and_then(|body| body.operand_row(span, position));
        let layout = laid.and_then(|laid| self.laid_elements(laid, span));
        let Some(ElementLayout::Row { size, align }) = layout else {
            return value;
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Cow, "placedRow"),
            [value, size, align],
        )
    }

    /// The type parameter of the impl of the crate's for every `Cow` that one of `proofs` selects
    /// for `instantiated`, the `Cow` a type parameter of generic code, `generic` where it is known,
    /// is at: the impl's record takes a value of that parameter as the impl's `Cow`. A proof of a
    /// bound of another parameter at the same `Cow` takes none of it.
    pub(super) fn witnessed_cow_param(
        &self,
        proofs: &[Proof],
        (generic, instantiated): (Option<&Type>, &Type),
    ) -> Option<Type> {
        cow_parts(instantiated)?;
        proofs.iter().find_map(|proof| {
            let ProofSource::Local(symbol) = proof.source else {
                return None;
            };
            let other = generic
                .zip(proof.declared_trait_ref.as_deref())
                .is_some_and(|(generic, declared)| declared.self_ty != *generic);
            if proof.trait_ref.self_ty != *instantiated || other {
                return None;
            }
            let implementation = self.index.implementation_of(symbol)?;
            cow_param(&implementation.self_ty).cloned()
        })
    }

    /// The type a call names one of the callee's type parameters at where the call fixes it at
    /// `argument`, a `Cow` of a slice whose bound one of `proofs` proves by an impl of the crate's
    /// for every `Cow` that keeps where what it borrows lies: the `Cow` that impl's record takes,
    /// of the slice or the `Ref` of where it lies.
    pub(crate) fn witnessed_argument_type(
        &self,
        (generic, argument): (Option<&Type>, &Type),
        proofs: &[Proof],
    ) -> Option<TSType<'a>> {
        let (borrowed, owned) = cow_parts(argument)?;
        if !matches!(borrowed, Type::Slice(_)) {
            return None;
        }
        let param = self.witnessed_cow_param(proofs, (generic, argument))?;
        if !self.addressed_pointee(&param) {
            return None;
        }
        let lent = Type::Reference {
            mutable: false,
            pointee: Ty::new(borrowed.clone()),
        };
        let placed =
            self.runtime_type_with_arguments(RuntimeType::Ref, vec![self.compile_type(&lent)]);
        Some(self.runtime_type_with_arguments(
            RuntimeType::Cow,
            vec![
                self.js.ty_union(vec![self.compile_type(&lent), placed]),
                self.compile_type(owned),
            ],
        ))
    }

    /// `record`, of `proof`, where it is the standard library's impl for a `Cow` of a slice that
    /// one of `proofs` proves by an impl of the crate's for every `Cow` that keeps where what it
    /// borrows lies: generic code holds one value of the type, the impl's placed `Cow`, which the
    /// record reads as the `Cow` of the value it was placed as, and whose borrow lies where its
    /// `Ref` says, for a record of `Deref`, `AsRef` or `Borrow` that says where it lends.
    pub(in crate::expressions) fn kept_cow_record(
        &self,
        record: JsExpression<'a>,
        proof: &Proof,
        proofs: &[Proof],
    ) -> JsExpression<'a> {
        let instantiated = &proof.trait_ref.self_ty;
        let generic = proof
            .declared_trait_ref
            .as_deref()
            .map(|declared| &declared.self_ty);
        let slice =
            cow_parts(instantiated).is_some_and(|(borrowed, _)| matches!(borrowed, Type::Slice(_)));
        let kept = matches!(proof.source, ProofSource::Standard)
            && slice
            && self
                .witnessed_cow_param(proofs, (generic, instantiated))
                .is_some_and(|param| self.addressed_pointee(&param));
        let TraitId::Std(trait_id) = proof.trait_ref.trait_id else {
            return record;
        };
        let adapter = if let StdTrait::Fmt(_) = trait_id {
            Some("keptFmt")
        } else {
            [
                (StdTrait::PartialEq, "keptPartialEq"),
                (StdTrait::PartialOrd, "keptPartialOrd"),
                (StdTrait::Ord, "keptOrd"),
                (StdTrait::Hash, "keptHash"),
                (StdTrait::Clone, "keptClone"),
                (StdTrait::Deref, "keptDeref"),
                (StdTrait::View(ViewTrait::AsRef), "keptAsRef"),
                (StdTrait::View(ViewTrait::Borrow), "keptBorrow"),
            ]
            .into_iter()
            .find_map(|(candidate, adapter)| (candidate == trait_id).then_some(adapter))
        };
        match adapter.filter(|_| kept) {
            Some(adapter) => self
                .js
                .call(self.runtime_member(RuntimeValue::Cow, adapter), [record]),
            None => record,
        }
    }

    /// `value`, of `handed`, handed at `site` to what a function declares `declared`, a value of
    /// one of its type parameters or a shared reference to one, at a `Cow` whose bound one of
    /// `proofs` proves by an impl of the crate's for every `Cow`: crossed where the impl keeps
    /// where what its `Cow` borrows lies, and otherwise the impl noted as one that must where the
    /// caller's `Cow` does. One handed as its `Ref`, as `kept` says, is handed as it is.
    pub(in crate::expressions) fn witnessed_cow(
        &self,
        value: JsExpression<'a>,
        (declared, handed): (&Type, &Type),
        (proofs, kept): (&[Proof], bool),
        site: (SpanId, usize),
    ) -> JsExpression<'a> {
        if kept {
            return value;
        }
        // One that holds such values inside another type is walked whole.
        let Some((generic, instantiated)) = witnessed_value(declared, handed) else {
            return self.handed_within_cows(value, (declared, handed), proofs, site);
        };
        let (Some(param), Some((borrowed, _))) = (
            self.witnessed_cow_param(proofs, (Some(generic), instantiated)),
            cow_parts(instantiated),
        ) else {
            return value;
        };
        // The call names the parameter at the `Cow` the impl's record takes
        // (`witnessed_argument_type`), which a placed slice is one of.
        if self.addressed_pointee(&param) {
            return self.crossed_to_kept(value, handed, site);
        }
        if self.addressed.own().holds(borrowed) {
            self.keep_cow_param(&param);
        }
        value
    }

    /// Each of `values`, of `arguments` to the method `method` of a trait of the crate's at the
    /// call at `span`, that is a value of one of the method's own type parameters, `witnessed_cow`
    /// by `proofs`, the proofs of the method's own bounds.
    pub(in crate::expressions) fn witnessed_method_cows(
        &self,
        values: &mut [JsExpression<'a>],
        (method, arguments): (SymbolId, &[&Expression]),
        proofs: &[Proof],
        span: SpanId,
    ) {
        let Some((_, declared)) = self.declared_method(method) else {
            return;
        };
        for (position, ((value, argument), own)) in values
            .iter_mut()
            .zip(arguments)
            .zip(&declared.params)
            .enumerate()
        {
            if !own_value(&declared.generics, own) {
                continue;
            }
            let kept = self.requirement_ref(method, Slot::Parameter(position), &argument.ty);
            let handed = std::mem::replace(value, self.js.undefined());
            *value = self.witnessed_cow(
                handed,
                (own, &argument.ty),
                (proofs, kept),
                (span, position),
            );
        }
    }

    /// `called`, what a call of the method `method` of a trait of the crate's gives as `output`,
    /// `given_witnessed_cow` where the method declares it gives a value of one of its own type
    /// parameters, and `given_within_cows` where it gives them inside another type.
    pub(in crate::expressions) fn given_method_cow(
        &self,
        called: JsExpression<'a>,
        (method, proofs): (SymbolId, &[Proof]),
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        match self.declared_method(method) {
            Some((_, declared)) if own_value(&declared.generics, &declared.output) => {
                self.given_witnessed_cow(called, (&declared.output, proofs), output, span)
            }
            Some((_, declared)) => {
                self.given_within_cows(called, (&declared.output, proofs), output, span)
            }
            None => called,
        }
    }

    /// `called`, what a call gives as `output` of what declares it gives `declared`, as the caller
    /// holds it where that is a value of one of the callee's type parameters at a `Cow` whose bound
    /// one of `proofs` proves by an impl of the crate's for every `Cow` that keeps where what it
    /// borrows lies: the value of a `Ref` a slice was handed to it placed as. One held inside
    /// another type is `given_within_cows`.
    pub(in crate::expressions) fn given_witnessed_cow(
        &self,
        called: JsExpression<'a>,
        (declared, proofs): (&Type, &[Proof]),
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some((generic, instantiated)) = witnessed_value(declared, output) else {
            return self.given_within_cows(called, (declared, proofs), output, span);
        };
        let (Some(param), Some((borrowed, owned))) = (
            self.witnessed_cow_param(proofs, (Some(generic), instantiated)),
            cow_parts(instantiated),
        ) else {
            return called;
        };
        // A caller that holds the borrow as its `Ref` is given back the `Cow` it handed.
        if !self.addressed_pointee(&param) || self.addressed_pointee(borrowed) {
            return called;
        }
        // What the `Cow` borrows is named as the call names the type parameter, a `Cow` of it.
        let lent = Type::Reference {
            mutable: false,
            pointee: Ty::new(borrowed.clone()),
        };
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Cow, "plainGivenIn"),
            vec![self.compile_type(&lent), self.compile_type(owned)],
            vec![called],
        )
    }
}
