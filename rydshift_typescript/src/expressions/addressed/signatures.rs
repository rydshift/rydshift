//! Which slots of a function's signature take or give an addressed reference as its `Ref`: those
//! of a function that keeps them (`addressed_parameter`), and those a trait declares of a type
//! parameter or a projection, which generic code holds as what it is instantiated at.

use rydshift_ir::item::{Function, Item, TraitMethod};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;

/// A parameter of a function, by position, or its result.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Slot {
    Parameter(usize),
    Output,
}

impl<'ir> TsCodegen<'ir, '_> {
    /// Whether `function` takes or gives the addressed reference `ty` at `slot` as its `Ref`.
    pub(crate) fn signature_ref(&self, function: &Function, slot: Slot, ty: &Type) -> bool {
        if !self.addressed_reference(ty) {
            return false;
        }
        if self.addressed_parameter(function, ty) {
            return true;
        }
        self.requirement_of(function.symbol)
            .and_then(|method| declared_at(method, slot))
            .is_some_and(names_parameter)
    }

    /// Whether a call of the trait's method `method` hands or takes the addressed reference `ty`
    /// at `slot` as its `Ref`: where the trait declares it of a type parameter or a projection.
    pub(crate) fn requirement_ref(&self, method: SymbolId, slot: Slot, ty: &Type) -> bool {
        self.addressed_reference(ty)
            && self
                .declared_method(method)
                .and_then(|declared| declared_at(declared, slot))
                .is_some_and(names_parameter)
    }

    /// Whether `method`, a method of a trait of the crate's, takes its receiver `&Self` as the
    /// place it was made of: where the crate reads the address of a pointer to `Self`, every impl
    /// of it does.
    pub(crate) fn kept_receiver(&self, method: &TraitMethod) -> bool {
        matches!(
            method.params.first(),
            Some(Type::Reference { mutable: false, pointee })
                if matches!(pointee.as_ref(), Type::Parameter(parameter) if parameter.is_self)
                    && self.addressed.own().holds(pointee)
        )
    }

    /// Refuses `argument`, handed at `position` of the trait's method `method`, where the trait
    /// declares a shared reference to a type parameter there whose address the crate reads and
    /// the argument's type is held by value but not addressed: generic code reads the address of
    /// what it is handed, which addressing that type places.
    pub(crate) fn refuse_unkept_argument(
        &self,
        method: SymbolId,
        position: usize,
        argument: &rydshift_ir::expression::Expression,
    ) {
        let declared = self
            .declared_method(method)
            .and_then(|declared| declared_at(declared, Slot::Parameter(position)));
        let Some(Type::Reference {
            mutable: false,
            pointee: declared,
        }) = declared
        else {
            return;
        };
        if !names_parameter(declared) || !self.addressed.own().holds(declared) {
            return;
        }
        self.refuse_unaddressed(&argument.ty, declared, argument.span);
    }

    /// Refuses the shared reference type `ty` at `span` where what it points at is held by value
    /// but not addressed, and has no place of its own as a slice, text or a trait object does.
    /// `declared` is what the trait declares there, whose place every impl takes, whatever reads it.
    fn refuse_unaddressed(&self, ty: &Type, declared: &Type, span: rydshift_ir::symbol::SpanId) {
        let Type::Reference {
            mutable: false,
            pointee,
        } = ty
        else {
            return;
        };
        if self.addressed_pointee(pointee)
            || !self.held_by_value(pointee)
            || matches!(
                pointee.as_ref(),
                Type::Slice(_) | Type::Str | Type::TraitObject(_)
            )
        {
            return;
        }
        self.unplaced(pointee, span);
        self.addresses
            .borrow_mut()
            .through(pointee.as_ref().clone(), declared.clone());
    }

    /// Refuses the receiver `receiver` of `function`, an impl's method, where its trait's method
    /// keeps the place of its receiver and the type is held by value but not addressed: a call
    /// through a trait object hands it the place, which addressing its type takes. Where the impl
    /// keeps it and the trait does not, the trait's `Self` is refused, which addressing keeps.
    pub(crate) fn refuse_unkept_receiver(&self, function: &Function, receiver: Option<&Type>) {
        let (Some(receiver), Some(method), Some(span)) = (
            receiver,
            self.requirement_of(function.symbol),
            self.body.get().map(|body| body.value.span),
        ) else {
            return;
        };
        if self.kept_receiver(method) {
            if let Some(Type::Reference {
                pointee: declared, ..
            }) = method.params.first()
            {
                self.refuse_unaddressed(receiver, declared, span);
            }
            return;
        }
        if let (
            Type::Reference {
                mutable: false,
                pointee: kept,
            },
            Some(Type::Reference {
                mutable: false,
                pointee: declared,
            }),
        ) = (receiver, method.params.first())
            && matches!(declared.as_ref(), Type::Parameter(parameter) if parameter.is_self)
            && self.addressed_pointee(kept)
        {
            self.unplaced(declared, span);
            self.addresses
                .borrow_mut()
                .through(declared.as_ref().clone(), kept.as_ref().clone());
        }
    }

    /// The method of a trait of the crate's that `function` is an impl's of, or the default of.
    pub(crate) fn requirement_of(&self, function: SymbolId) -> Option<&'ir TraitMethod> {
        match self.index.item_of(function)? {
            Item::Impl(implementation) => {
                let trait_item = self
                    .index
                    .user_trait(implementation.trait_ref.as_ref()?.trait_id)?;
                let name = self.krate.symbols.get(function).map(|symbol| &symbol.name);
                trait_item.methods.iter().find(|method| {
                    self.krate
                        .symbols
                        .get(method.symbol)
                        .map(|symbol| &symbol.name)
                        == name
                })
            }
            Item::Trait(trait_item) => trait_item.methods.iter().find(|method| {
                method
                    .default
                    .as_ref()
                    .is_some_and(|default| default.symbol == function)
            }),
            Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) | Item::Function(_) => None,
        }
    }
}

/// What `method` declares at `slot`.
fn declared_at(method: &TraitMethod, slot: Slot) -> Option<&Type> {
    match slot {
        Slot::Parameter(position) => method.params.get(position),
        Slot::Output => Some(&method.output),
    }
}

/// Whether `declared` is a type parameter, `Self` among them, or a projection, or a shared
/// reference to one, which an impl takes as the `Ref` of its type where that is addressed.
fn names_parameter(declared: &Type) -> bool {
    let parameter = |ty: &Type| matches!(ty, Type::Parameter(_) | Type::Projection { .. });
    parameter(declared)
        || matches!(declared, Type::Reference { mutable: false, pointee } if parameter(pointee))
}
