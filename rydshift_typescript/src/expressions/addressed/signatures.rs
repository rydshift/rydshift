//! Which slots of a function's signature take or give an addressed reference as its `Ref`: those
//! of a function that keeps them (`addressed_parameter`), and those a trait declares of a type
//! parameter or a projection, which generic code holds as what it is instantiated at, or of a type
//! whose addresses the crate that declares the trait reads.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::item::{Function, Item, Trait, TraitMethod};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::generic_pointee;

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
        if self.addressed_parameter(function, ty)
            || matches!(slot, Slot::Output) && self.lends_standard_part(function)
        {
            return true;
        }
        self.requirement_of(function.symbol)
            .and_then(|(trait_item, method)| Some((trait_item, declared_at(method, slot)?)))
            .is_some_and(|(trait_item, declared)| self.kept_requirement(trait_item, declared))
    }

    /// Whether `function`, the method of an impl of a trait of the standard library's that lends a
    /// part of its receiver, gives that as its `Ref`, which the impl's record reads.
    pub(crate) fn lends_standard_part(&self, function: &Function) -> bool {
        let standard = matches!(
            self.index.item_of(function.symbol),
            Some(Item::Impl(implementation))
                if implementation.trait_ref.as_ref().is_some_and(|trait_ref| matches!(
                    trait_ref.trait_id,
                    TraitId::Std(std_trait) if std_trait.lends_part()
                ))
        );
        standard
            && matches!(&function.output, Type::Reference { mutable: false, pointee }
                if self.addressed.signature_holds(function, pointee))
    }

    /// Whether a method of `trait_item` takes or gives an addressed reference it declares as
    /// `declared` as its `Ref`: one of a type parameter or a projection, or of a type whose
    /// addresses the crate that declares the trait reads.
    fn kept_requirement(&self, trait_item: &Trait, declared: &Type) -> bool {
        names_parameter(declared)
            || matches!(declared, Type::Reference { mutable: false, pointee }
                if self.addressed.trait_holds(trait_item, pointee))
    }

    /// Whether a call of the trait's method `method` hands or takes the addressed reference `ty`
    /// at `slot` as its `Ref` (`kept_requirement`).
    pub(crate) fn requirement_ref(&self, method: SymbolId, slot: Slot, ty: &Type) -> bool {
        self.addressed_reference(ty)
            && self
                .declared_method(method)
                .and_then(|(trait_item, method)| Some((trait_item, declared_at(method, slot)?)))
                .is_some_and(|(trait_item, declared)| self.kept_requirement(trait_item, declared))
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
            .and_then(|(trait_item, method)| {
                Some((trait_item, declared_at(method, Slot::Parameter(position))?))
            });
        let Some((trait_item, declared)) = declared else {
            return;
        };
        self.refuse_apart(trait_item, declared, &argument.ty, argument.span);
        let Type::Reference {
            mutable: false,
            pointee: declared,
        } = declared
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
        let (Some(receiver), Some((_, method)), Some(span)) = (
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

    /// Refuses the parameters `params` and the result of `function`, an impl's method, whose places
    /// one of it and its trait's method keeps and the other does not.
    pub(crate) fn refuse_unkept_signature(
        &self,
        function: &Function,
        params: &[rydshift_ir::item::Param],
    ) {
        let (Some((trait_item, method)), Some(span)) = (
            self.requirement_of(function.symbol),
            self.body.get().map(|body| body.value.span),
        ) else {
            return;
        };
        for (declared, param) in method.params.iter().zip(params) {
            self.refuse_apart(trait_item, declared, &param.ty, span);
        }
        self.refuse_apart(trait_item, &method.output, &function.output, span);
    }

    /// Refuses `output`, what a call of the trait's method `method` gives at `span`, where the call
    /// keeps its place and the trait does not.
    pub(crate) fn refuse_unkept_output(
        &self,
        method: SymbolId,
        output: &Type,
        span: rydshift_ir::symbol::SpanId,
    ) {
        if let Some((trait_item, method)) = self.declared_method(method) {
            self.refuse_apart(trait_item, &method.output, output, span);
        }
    }

    /// `given`, handed to change as `declared`, a mutable reference to a type parameter whose place its
    /// taker `keeps`: a place of a value held by value, which a reference to it says where it lies once it is
    /// addressed.
    pub(crate) fn keeps_changed(
        &self,
        keeps: impl Fn(&Type) -> bool,
        declared: &Type,
        given: &Type,
    ) {
        if let (
            Type::Reference {
                mutable: true,
                pointee: parameter,
            },
            Type::Reference {
                mutable: true,
                pointee: changed,
            },
        ) = (declared, given)
            && matches!(**parameter, Type::Parameter(_) | Type::Projection { .. })
            && !matches!(**changed, Type::Parameter(_) | Type::Projection { .. })
            && self.reference_is_boxed(changed)
            && !self.addressed_pointee(changed)
            && keeps(parameter)
        {
            self.addresses
                .borrow_mut()
                .changed(changed.as_ref().clone(), parameter.as_ref().clone());
        }
    }

    /// Notes, of the struct or enum `symbol`, generated with the crate's code, at `arguments`, each
    /// type parameter it holds a shared reference to a value of, or what stands for it there, where
    /// the crate keeps the place of the one and not of the other: the field is one of both.
    pub(crate) fn keeps_generic_fields(&self, symbol: SymbolId, arguments: &[Type]) {
        if arguments.is_empty()
            || self.addressed.own().set().is_empty()
            || !self.addressed.alike(symbol.krate)
        {
            return;
        }
        let Some((adt, fields)) = self
            .index
            .adt(symbol)
            .and_then(|adt| Some((adt, adt.fields()?)))
        else {
            return;
        };
        let mut referred = Vec::new();
        for field in fields.variants.iter().flat_map(|variant| &variant.fields) {
            field.ty.shared_pointees(&mut referred);
        }
        for parameter in &referred {
            if !matches!(parameter, Type::Parameter(_)) {
                continue;
            }
            let held = adt.field_type(parameter, arguments, &[]);
            if held == *parameter || !self.held_by_value(&held) {
                continue;
            }
            let (unkept, kept) = match (
                self.addressed.own().holds(parameter),
                self.addressed_pointee(&held),
            ) {
                (false, true) => (parameter.clone(), held),
                (true, false) => (held, parameter.clone()),
                (true, true) | (false, false) => continue,
            };
            self.addresses.borrow_mut().through(unkept, kept);
        }
    }

    /// Has the crate keep the places of references to what `arguments` instance the type parameters of
    /// the function `symbol` at, where the function keeps those of one that its bounds name inside
    /// what it is handed: an iterator's item, or what a callable takes or gives, which pass as the
    /// caller holds them.
    pub(crate) fn keeps_bound_references(&self, symbol: SymbolId, arguments: &[Type]) {
        if arguments.is_empty() || !self.addressed.alike(symbol.krate) {
            return;
        }
        let Some(callee) = self.index.function(symbol) else {
            return;
        };
        let generics = || {
            callee
                .parent_generics
                .into_iter()
                .chain([&callee.function.generics])
        };
        let mut referred = Vec::new();
        for generics in generics() {
            let bound = generics.bounds.iter().flat_map(TraitRef::types);
            let fixed = generics.projections.iter().map(|equality| &equality.value);
            for ty in bound.chain(fixed) {
                ty.shared_pointees(&mut referred);
            }
        }
        let params = generics()
            .flat_map(|generics| &generics.params)
            .filter(|param| matches!(param.kind, GenericParamKind::Type));
        for (param, instance) in params.zip(arguments) {
            let parameter = Type::Parameter(param.id.clone());
            if referred.contains(&parameter)
                && self.addressed.own().holds(&parameter)
                && !generic_pointee(instance)
                && self.held_by_value(instance)
                && !matches!(instance, Type::Slice(_))
                && !self.addressed_pointee(instance)
            {
                self.addresses
                    .borrow_mut()
                    .through(instance.clone(), parameter);
            }
        }
    }

    /// Whether `declared`, a field of a struct or an enum, is a reference to a type parameter's
    /// value whose place the crate keeps, and `held`, the field at a type of the struct or enum,
    /// one to an object, which lies in itself.
    pub(crate) fn lends_generic_object(&self, declared: &Type, held: &Type) -> bool {
        matches!((declared, held), (
            Type::Reference { mutable: false, pointee: parameter },
            Type::Reference { mutable: false, pointee: object },
        ) if matches!(**parameter, Type::Parameter(_))
            && self.addressed.own().holds(parameter)
            && !self.held_by_value(object))
    }

    /// Whether `declared`, a field of a struct or an enum, refers to a type parameter's value whose
    /// place the crate keeps in `held`, the field's type at a type of the struct or enum.
    pub(crate) fn generic_places(&self, declared: &Type, held: &Type) -> bool {
        let mut referred = Vec::new();
        declared.shared_pointees(&mut referred);
        if !referred
            .iter()
            .any(|pointee| matches!(pointee, Type::Parameter(_) | Type::Projection { .. }))
        {
            return false;
        }
        let mut kept = Vec::new();
        held.shared_pointees(&mut kept);
        kept.iter().any(|pointee| self.addressed_pointee(pointee))
    }

    /// Refuses a shared reference to a type that names type parameters, `Option<T>` of
    /// `&Option<T>`, that a method of `trait_item` declares, where `own`, what an impl or a call has
    /// there, keeps its place and the trait does not, or the other way around: addressing the one
    /// that does not makes the two alike.
    fn refuse_apart(
        &self,
        trait_item: &Trait,
        declared: &Type,
        own: &Type,
        span: rydshift_ir::symbol::SpanId,
    ) {
        self.keeps_changed(
            |parameter| self.addressed.trait_holds(trait_item, parameter),
            declared,
            own,
        );
        let (
            Type::Reference {
                mutable: false,
                pointee: required,
            },
            Type::Reference {
                mutable: false,
                pointee: given,
            },
        ) = (declared, own)
        else {
            return;
        };
        // A slice and a trait object say where they lie themselves (`addressed_pointee`).
        if names_parameter(declared)
            || matches!(**required, Type::Slice(_) | Type::TraitObject(_))
            || !required.mentions_parameters()
            || !self.held_by_value(given)
        {
            return;
        }
        let (unkept, kept) = match (
            self.addressed.trait_holds(trait_item, required),
            self.addressed_pointee(given),
        ) {
            (true, false) => (given, required),
            (false, true) if self.addressed.trait_grows(trait_item) => (required, given),
            (true, true) | (false, false | true) => return,
        };
        self.unplaced(unkept, span);
        self.addresses
            .borrow_mut()
            .through(unkept.as_ref().clone(), kept.as_ref().clone());
    }

    /// The method of a trait of the crate's that `function` is an impl's of, or the default of,
    /// with the trait.
    pub(crate) fn requirement_of(
        &self,
        function: SymbolId,
    ) -> Option<(&'ir Trait, &'ir TraitMethod)> {
        match self.index.item_of(function)? {
            Item::Impl(implementation) => {
                let trait_item = self
                    .index
                    .user_trait(implementation.trait_ref.as_ref()?.trait_id)?;
                let name = self.krate.symbols.get(function).map(|symbol| &symbol.name);
                trait_item
                    .methods
                    .iter()
                    .find(|method| {
                        self.krate
                            .symbols
                            .get(method.symbol)
                            .map(|symbol| &symbol.name)
                            == name
                    })
                    .map(|method| (trait_item, method))
            }
            Item::Trait(trait_item) => trait_item
                .methods
                .iter()
                .find(|method| {
                    method
                        .default
                        .as_ref()
                        .is_some_and(|default| default.symbol == function)
                })
                .map(|method| (trait_item, method)),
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
