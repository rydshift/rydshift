//! Which slots of a function's signature take or give an addressed reference as its `MutRef`:
//! those of a function that keeps them (`addressed_parameter`), and those a trait declares of a
//! type parameter or a projection, or a shared reference to one, which generic code holds as what
//! it is instantiated at, or of a type the crate that declares the trait keeps. Any other slot takes
//! and gives the value, as a trait's requirement declares it.

use rydshift_ir::call::{Call, CallItem, ProofSource, TraitId, TraitMethodId};
use rydshift_ir::island::home::Reached;
use rydshift_ir::item::{Code, Function, Trait, TraitMethod};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::index::Owner;
use crate::swift::Type as SwiftType;
use crate::types::{lends_apart, mutable_reference_is_object};

/// A parameter of a function, by position, or its result.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Slot {
    Parameter(usize),
    Output,
}

/// Whether a trait declares `declared` as a value of a type parameter or a projection, `Self` or
/// `Self::Token`: a reference that stands for one is held as generic code holds any value of it.
fn generic_value(declared: &Type) -> bool {
    matches!(declared, Type::Parameter(_) | Type::Projection { .. })
}

impl<'ir> SwiftCodegen<'ir> {
    /// Whether `ty` is a shared reference held as the `MutRef` of its place wherever its type is
    /// written: one to a value Swift holds by value whose address the crate reads, or to a slice of
    /// such, held as its `MutSlice`.
    pub(crate) fn held_reference(&self, ty: &Type) -> bool {
        matches!(
            ty,
            Type::Reference { mutable: false, pointee }
                if self.addressed_slice(pointee)
                    || !matches!(**pointee, Type::Str | Type::Slice(_) | Type::TraitObject(_))
                        && self.addressed_pointee(pointee)
        )
    }

    /// Whether `function`, a function of a module or of a type's own impl an island reaches through
    /// one export, takes and gives a shared reference to a sized value the crate addresses as its
    /// `MutRef`, which crosses as the value and is given back as the program's own where it refers
    /// to what the program lent (`IslandCodecs.heldValue`).
    pub(crate) fn places_island_references(&self, function: &Function) -> bool {
        matches!(
            self.context.index.function(function.symbol),
            Some((Owner::Module | Owner::Inherent(_), _))
        ) && matches!(&function.code, Code::Island(island) if matches!(island.reached, Reached::Whole(_)))
    }

    /// Whether `function` takes or gives the addressed reference `ty` at `slot` as its `MutRef`.
    pub(crate) fn signature_ref(&self, function: &Function, slot: Slot, ty: &Type) -> bool {
        if !self.held_reference(ty) {
            return false;
        }
        if self.addressed_parameter(function, ty)
            || matches!(slot, Slot::Output | Slot::Parameter(0)) && self.standard_part(function, ty)
        {
            return true;
        }
        self.trait_requirement_of(function.symbol)
            .and_then(|(trait_item, method)| Some((trait_item, declared_at(method, slot)?)))
            .is_some_and(|(trait_item, declared)| {
                generic_value(declared) || self.kept_requirement(trait_item, declared)
            })
    }

    /// Whether `function`, the method of an impl of a trait of the standard library's that lends a
    /// part of its receiver, takes its receiver or gives that part as its `MutRef`, in a member of
    /// its own beside the one that meets the runtime's requirement with the values
    /// (`items/shims.rs`).
    pub(crate) fn lends_standard_part(&self, function: &Function) -> bool {
        self.standard_part(function, &function.output)
            || function
                .parameter_types()
                .first()
                .is_some_and(|receiver| self.standard_part(function, receiver))
    }

    /// Whether `function`, the method of an impl of a trait of the standard library's, gives slices
    /// that keep their places inside what it gives, which the runtime's requirement gives as the
    /// slices.
    pub(crate) fn gives_placed_inside(&self, function: &Function) -> bool {
        let standard = matches!(
            self.context.index.function(function.symbol),
            Some((Owner::TraitImpl(implementation), _))
                if implementation
                    .trait_ref
                    .as_ref()
                    .is_some_and(|trait_ref| trait_ref.trait_id == TraitId::Std(StdTrait::BufRead))
        );
        let mut inside = Vec::new();
        function.output.shared_pointees(&mut inside);
        standard && inside.iter().any(|pointee| self.addressed_slice(pointee))
    }

    /// Whether `ty`, the receiver of such a method or what it gives, is held as its `MutRef`.
    fn standard_part(&self, function: &Function, ty: &Type) -> bool {
        let standard = matches!(
            self.context.index.function(function.symbol),
            Some((Owner::TraitImpl(implementation), _))
                if implementation.trait_ref.as_ref().is_some_and(|trait_ref| matches!(
                    trait_ref.trait_id,
                    TraitId::Std(std_trait) if std_trait.lends_part()
                ))
        );
        standard
            && self.held_reference(ty)
            && matches!(ty, Type::Reference { pointee, .. }
                if self.context.addressed.signature_holds(function, pointee))
    }

    /// Whether a requirement of `trait_item` takes or gives what it declares, `declared`, as a
    /// `MutRef`: a shared reference to a type parameter or a projection the crate reads the
    /// address of, or to another type the crate that declares the trait does.
    pub(crate) fn kept_requirement(&self, trait_item: &Trait, declared: &Type) -> bool {
        self.held_reference(declared)
            && (names_parameter(declared)
                || matches!(declared, Type::Reference { pointee, .. }
                    if self.context.addressed.trait_holds(trait_item, pointee)))
    }

    /// Whether a call of the trait's method `method` hands or takes the addressed reference `ty`
    /// at `slot` as its `MutRef`, as its requirement does (`kept_requirement`).
    pub(crate) fn requirement_ref(&self, method: SymbolId, slot: Slot, ty: &Type) -> bool {
        self.held_reference(ty)
            && self
                .context
                .index
                .declared_method(method)
                .and_then(|(trait_item, method)| Some((trait_item, declared_at(method, slot)?)))
                .is_some_and(|(trait_item, declared)| {
                    generic_value(declared) || self.kept_requirement(trait_item, declared)
                })
    }

    /// The type of the impl of a trait of the crate's whose method `call` calls, where the trait's
    /// requirement declares `Self` at `slot`: what the call has there is held as that impl writes
    /// its type. The impl is the method's own, or the one the call's proof selects.
    pub(crate) fn selected_self(&self, call: &Call, slot: Slot) -> Option<&'ir Type> {
        let index = &self.context.index;
        let (declared, implementation) = match &call.item {
            CallItem::Function(function) => {
                let (_, declared) = self.trait_requirement_of(*function)?;
                let Owner::TraitImpl(implementation) = index.function(*function)?.0 else {
                    return None;
                };
                (declared, implementation)
            }
            CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } => {
                let (_, declared) = index.declared_method(*method)?;
                let ProofSource::Local(implementation) = call.proofs.first()?.source else {
                    return None;
                };
                (declared, index.implementation(implementation)?)
            }
            CallItem::Std(_) | CallItem::Host(_) | CallItem::TraitMethod { .. } => return None,
        };
        matches!(declared_at(declared, slot)?, Type::Parameter(id) if id.is_self)
            .then_some(&implementation.self_ty)
    }

    /// The method of a trait that `function` is an impl's of, or the default of, with the trait.
    pub(crate) fn trait_requirement_of(
        &self,
        function: SymbolId,
    ) -> Option<(&'ir Trait, &'ir TraitMethod)> {
        let index = &self.context.index;
        match index.function(function)?.0 {
            Owner::TraitImpl(implementation) => {
                let trait_ref = implementation.trait_ref.as_ref()?;
                let rydshift_ir::call::TraitId::User(trait_symbol) = trait_ref.trait_id else {
                    return None;
                };
                let trait_item = index.trait_item(trait_symbol)?;
                let symbols = &self.context.krate.symbols;
                let name = symbols.get(function).map(|symbol| &symbol.name);
                trait_item
                    .methods
                    .iter()
                    .find(|method| symbols.get(method.symbol).map(|symbol| &symbol.name) == name)
                    .map(|method| (trait_item, method))
            }
            Owner::Trait(trait_item) => trait_item
                .methods
                .iter()
                .find(|method| {
                    method
                        .default
                        .as_ref()
                        .is_some_and(|default| default.symbol == function)
                })
                .map(|method| (trait_item, method)),
            Owner::Module | Owner::Inherent(_) => None,
        }
    }

    /// The Swift type of the slot `slot` of `function`, of type `ty`: an addressed reference it
    /// takes or gives as the value is written as that value's type.
    pub(crate) fn slot_type(
        &self,
        function: &Function,
        slot: Slot,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        match ty {
            Type::Reference { pointee, .. }
                if self.held_reference(ty) && !self.signature_ref(function, slot, ty) =>
            {
                self.swift_type(pointee, Some(span))
            }
            _ => self.swift_type(ty, Some(span)),
        }
    }

    /// The Swift type of what a requirement of `trait_item` declares at a slot, `ty`: an addressed
    /// reference is its `MutRef` where the requirement keeps it (`kept_requirement`), and the value
    /// otherwise, as every impl takes and gives it.
    pub(crate) fn requirement_slot_type(
        &self,
        trait_item: &Trait,
        ty: &Type,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        match ty {
            Type::Reference { pointee, .. }
                if self.held_reference(ty) && !self.kept_requirement(trait_item, ty) =>
            {
                self.swift_type(pointee, span)
            }
            _ => self.swift_type(ty, span),
        }
    }

    /// Refuses `argument`, handed at `declared` of a trait's method, where that is a shared
    /// reference to a type parameter whose address the crate reads and the argument's type is
    /// held by value but not addressed: the method takes the `MutRef` of what it is handed, which
    /// addressing that type makes.
    pub(crate) fn refuse_unkept(&self, declared: &Type, argument: &Type, span: SpanId) {
        if let Type::Reference {
            mutable: false,
            pointee: declared,
        } = declared
            && names_parameter(declared)
            && self.held_reference(&Type::Reference {
                mutable: false,
                pointee: declared.clone(),
            })
            && let Type::Reference {
                mutable: false,
                pointee,
            } = argument
            && !matches!(
                pointee.as_ref(),
                Type::Slice(_) | Type::Str | Type::TraitObject(_)
            )
            && !self.addressed_pointee(pointee)
            && matches!(
                self.pointer_addressing(pointee),
                Some(crate::types::Addressing::Valued)
            )
        {
            let mut addresses = self.context.addresses.borrow_mut();
            addresses.unplaced(pointee.as_ref().clone(), span);
            addresses.changed(pointee.as_ref().clone(), declared.as_ref().clone());
            // Every impl takes the place its trait's method does, whatever reads it.
            if !lends_apart(pointee) {
                addresses.through(pointee.as_ref().clone(), declared.as_ref().clone());
            }
        }
    }

    /// Has a trait's method keep the place of `declared`, a shared reference to a type parameter it
    /// takes, where a call hands it `argument`, whose place the crate keeps.
    pub(crate) fn keep_required(&self, declared: &Type, argument: &Type) {
        if let Type::Reference {
            mutable: false,
            pointee,
        } = declared
            && names_parameter(declared)
            && self.held_reference(argument)
            && !self.held_reference(declared)
        {
            self.context
                .addresses
                .borrow_mut()
                .alike(pointee.as_ref().clone());
        }
    }

    /// Whether `function` takes or gives as `declared`, an addressed reference to one of its type
    /// parameters, what is a shared slice at the call, `handed`: the `MutRef` of the window
    /// (`MutSlice.lent`), which keeps where its elements lie.
    pub(crate) fn keeps_generic_slice(
        &self,
        function: &Function,
        declared: &Type,
        handed: &Type,
    ) -> bool {
        names_parameter(declared)
            && self.addressed_parameter(function, declared)
            && matches!(
                handed,
                Type::Reference { mutable: false, pointee } if matches!(**pointee, Type::Slice(_))
            )
    }

    /// Whether `function` gives as `declared`, an addressed reference to one of its type parameters,
    /// what is text at the call, `given`: the `MutRef` of the text.
    pub(crate) fn gives_generic_text(
        &self,
        function: &Function,
        declared: &Type,
        given: &Type,
    ) -> bool {
        matches!(declared, Type::Reference { .. })
            && names_parameter(declared)
            && self.addressed_parameter(function, declared)
            && matches!(given, Type::Reference { mutable: false, pointee }
                if matches!(**pointee, Type::Str))
    }

    /// Whether `function`, a method of an impl, takes at `slot` a shared slice that its trait's method
    /// declares as a reference to a type parameter whose place it keeps: the `MutRef` of the
    /// window, which every impl takes of its own type.
    pub(crate) fn takes_generic_slice(&self, function: &Function, slot: Slot, ty: &Type) -> bool {
        matches!(
            ty,
            Type::Reference { mutable: false, pointee } if matches!(**pointee, Type::Slice(_))
        ) && self
            .trait_requirement_of(function.symbol)
            .and_then(|(_, method)| declared_at(method, slot))
            .is_some_and(|declared| names_parameter(declared) && self.held_reference(declared))
    }

    /// Whether `method` takes its receiver `&Self` as the `MutRef` of the place it was made of:
    /// where the crate reads the address of a pointer to `Self`, every impl of it does.
    pub(crate) fn kept_receiver(&self, method: &TraitMethod) -> bool {
        matches!(
            method.params.first(),
            Some(receiver @ Type::Reference { mutable: false, pointee })
                if matches!(pointee.as_ref(), Type::Parameter(parameter) if parameter.is_self)
                    && self.held_reference(receiver)
        )
    }

    /// Refuses the parameters and the result of `function`, an impl's method, whose places one of
    /// it and its trait's method keeps and the other does not.
    pub(crate) fn refuse_unkept_parameters(
        &self,
        function: &Function,
        params: &[Type],
        span: SpanId,
    ) {
        let Some((trait_item, method)) = self.trait_requirement_of(function.symbol) else {
            return;
        };
        for (declared, param) in method.params.iter().zip(params) {
            self.refuse_unkept(declared, param, span);
            self.refuse_unkept_requirement(declared, param, span);
            self.refuse_apart(trait_item, declared, param, span);
        }
        self.refuse_apart(trait_item, &method.output, &function.output, span);
    }

    /// `given`, handed to change as `declared`, a mutable reference to a type parameter whose place its
    /// taker `keeps`: a place of a value Swift holds by value, which a reference to it says where it lies once it is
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
            && !mutable_reference_is_object(changed)
            && !self.addressed_pointee(changed)
            && keeps(parameter)
        {
            self.context
                .addresses
                .borrow_mut()
                .changed(changed.as_ref().clone(), parameter.as_ref().clone());
        }
    }

    /// Refuses a shared reference to a type that names type parameters, `[T]` of `&[T]`, that a
    /// requirement of `trait_item` declares, where `own`, what an impl or a call has there, keeps
    /// its place and the requirement does not, or the other way around: addressing the one that
    /// does not makes the two alike.
    pub(crate) fn refuse_apart(
        &self,
        trait_item: &Trait,
        declared: &Type,
        own: &Type,
        span: SpanId,
    ) {
        self.keeps_changed(
            |parameter| self.context.addressed.trait_holds(trait_item, parameter),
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
        if names_parameter(declared) || !required.mentions_parameters() {
            return;
        }
        let (unkept, kept) = match (
            self.kept_requirement(trait_item, declared),
            self.held_reference(own),
        ) {
            (true, false) => (given, required),
            (false, true) if self.context.addressed.trait_grows(trait_item) => (required, given),
            (true, true) | (false, false | true) => return,
        };
        let mut addresses = self.context.addresses.borrow_mut();
        addresses.unplaced(unkept.as_ref().clone(), span);
        addresses.through(unkept.as_ref().clone(), kept.as_ref().clone());
    }

    /// Refuses what a trait's requirement declares, `declared`, a shared reference to a type
    /// parameter or a projection, where an impl keeps the place of its own type there, `param`:
    /// generic code then hands every impl the place, which addressing the parameter makes.
    fn refuse_unkept_requirement(&self, declared: &Type, param: &Type, span: SpanId) {
        if let Type::Reference {
            mutable: false,
            pointee,
        } = declared
            && names_parameter(declared)
            && !self.held_reference(declared)
            && self.held_reference(param)
        {
            let mut addresses = self.context.addresses.borrow_mut();
            addresses.unplaced(pointee.as_ref().clone(), span);
            if let Type::Reference { pointee: kept, .. } = param {
                addresses.through(pointee.as_ref().clone(), kept.as_ref().clone());
            }
        }
    }
}

/// Whether `trait_id` is a function trait, whose impls take what they are called with as a tuple
/// a caller makes of references of any place or none.
pub(crate) fn calls_through(trait_id: TraitId) -> bool {
    matches!(
        trait_id,
        TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
    )
}

/// What `method` declares at `slot`.
fn declared_at(method: &TraitMethod, slot: Slot) -> Option<&Type> {
    match slot {
        Slot::Parameter(position) => method.params.get(position),
        Slot::Output => Some(&method.output),
    }
}

/// Whether `declared` is a type parameter, `Self` among them, or a projection, or a shared
/// reference to one.
pub(crate) fn names_parameter(declared: &Type) -> bool {
    let parameter = |ty: &Type| matches!(ty, Type::Parameter(_) | Type::Projection { .. });
    parameter(declared)
        || matches!(declared, Type::Reference { mutable: false, pointee } if parameter(pointee))
}
