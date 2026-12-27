//! Where the places raw pointers are made of lie, for a back end that holds those places by
//! value and gives each pointer the address of storage it reserves for the variable the place is
//! a part of: which variables of a body need that storage, which reference locals a pointer is
//! made through (`roots.rs`), and which pointers the crate makes of places it cannot name, which
//! are refused where the crate reads the address of a pointer to what they point at. And what of a
//! variable stays where it is while the variable is assigned (`storage.rs`).

mod addressed;
mod asked;
mod bound;
mod boxes;
mod callables;
mod dereferenced;
mod formatted;
mod guards;
mod instances;
mod kept;
mod parameters;
mod published;
mod ranged;
mod reached;
mod roots;
mod shown;
mod storage;
mod temporary_parts;
mod unconverted;

pub use bound::{bound_parts, names_reference, parts_behind};
pub use boxes::BoxedAlike;
pub use callables::{Enclosing, Receiving, bound_params, carried_back, referred_in_bounds};
pub use guards::{
    cow_borrowed, dereferenced_guard, entered_map, forced_lazy, generic_cow, guard_local,
    lends_to_change_by_bound,
};
pub use roots::{
    AddressedPlaces, BorrowSite, PlaceRoot, borrowed_temporary, box_local, boxed_pointer,
    changed_box, dereferenced_holder, part_holder, place_root, pointer_local, reborrowed,
    referring_local, scoped_value, temporary,
};

pub use addressed::{Addressed, CrateAddresses, OwnAddressed};
pub use asked::{AddressedKind, Asked};
pub use dereferenced::dereferenced_calls;
pub use formatted::{
    formatted_elements, formatted_guard, formatted_reference, only_places, read_again,
};
pub use instances::ParameterInstances;
pub use kept::{Keeping, KeptReferences};
pub use parameters::{Parameter, Use};
pub use published::{PublishedAddressed, PublishedItem};
pub use ranged::indexes;
pub use reached::reads_place_of;
pub use shown::shown_values;
pub use storage::{Storage, StorageStep, keep_storage, stored_at};
pub use temporary_parts::temporary_root;
pub use unconverted::{awaits_source, unconverted};

use std::collections::BTreeMap;

use crate::Crate;
use crate::backend::Diagnostics;
use crate::symbol::SpanId;
use crate::types::Type;

/// What a crate's pointers to places held by value are made of and read as.
#[derive(Default)]
pub struct Addresses {
    read: Vec<Type>,
    /// What the crate's shared references keep the places of already, which a pointer to each is
    /// made of a named place for, whatever reads its address.
    addressed: Vec<Type>,
    /// Those and the types whose places it keeps though it reads no address of them.
    held: Vec<Type>,
    unplaced: Vec<(Type, SpanId)>,
    /// What a reference reaches a part of where a pointer to the part is made of no place the
    /// back end can name, with the part.
    through: Vec<(Type, Type)>,
    /// What is handed to change to code that keeps where a value of a type parameter lies, with
    /// that parameter.
    changed: Vec<(Type, Type)>,
    /// What an impl's references refer to where code that holds its trait's parameters keeps the
    /// places of those it hands the impl.
    alike: Vec<Type>,
    /// References of no place handed to parameters of the crate's functions, with what they
    /// point at and where.
    handed: Vec<(Parameter, Type, SpanId)>,
    /// Where each function reads the places its parameters are handed, or hands them on.
    parameters: BTreeMap<Parameter, Vec<Use>>,
    /// The types the crate instances its type parameters at, once its reads are instanced.
    instances: ParameterInstances,
}

impl Addresses {
    /// What a generation that keeps the places of references to `addressed` finds, the reads of
    /// addresses the generations before it found being `read`.
    pub fn of(addressed: &Addressed, read: Vec<Type>) -> Self {
        Self {
            read,
            addressed: addressed.types().to_vec(),
            held: addressed.every().cloned().collect(),
            ..Self::default()
        }
    }

    /// These, where the crate instances its type parameters at `instances`, which a generation
    /// asks of before its reads are instanced (`instances_of`).
    pub fn with_instances(mut self, instances: &ParameterInstances) -> Self {
        self.instances = instances.clone();
        self
    }

    /// The types `ty`, which names type parameters, stands for at the types the crate instances
    /// them at: `None` where it does not know them all.
    pub fn instances_of(&self, ty: &Type) -> Option<Vec<Type>> {
        let instanced = self.instances.instanced(ty);
        (!instanced.iter().any(Type::mentions_parameters)).then_some(instanced)
    }

    /// The types the crate reads the addresses of pointers to.
    pub fn reads(&self) -> &[Type] {
        &self.read
    }

    /// Whether the address of a pointer to `made` may be read, or what is reached through one: of
    /// `made` at a type parameter, at one of the types the crate instances it at.
    fn may_be_read(&self, made: &Type) -> bool {
        self.addressed.contains(made)
            || self.instances.instanced(made).iter().any(|instance| {
                self.addressed.contains(instance)
                    || self.read.iter().any(|read| meets(read, instance))
            })
    }

    /// The address of a pointer to `pointee` is read.
    pub fn read(&mut self, pointee: &Type) {
        if !self.read.contains(pointee) {
            self.read.push(pointee.clone());
        }
    }

    /// Each read at the type parameters of a function, read instead at each type `instances`
    /// says the crate instances them at, where it knows them all.
    pub fn instance(&mut self, instances: &ParameterInstances) {
        for read in std::mem::take(&mut self.read) {
            for instanced in instances.instanced(&read) {
                self.read(&instanced);
            }
        }
        self.instances = instances.clone();
    }

    /// A pointer to `pointee` is made at `span` of a place the back end cannot name.
    pub fn unplaced(&mut self, pointee: Type, span: SpanId) {
        self.unplaced.push((pointee, span));
    }

    /// A use of a reference of no place: refused where its place may be read, which a parameter
    /// it is handed to decides by what its function does with it.
    pub fn refuse(&mut self, refused: Use) {
        match refused.to {
            Some(parameter) => self.handed.push((parameter, refused.pointee, refused.span)),
            None => self.unplaced.push((refused.pointee, refused.span)),
        }
    }

    /// What `parameter`'s function does with the place it is handed: `uses`.
    pub fn parameter(&mut self, parameter: Parameter, uses: Vec<Use>) {
        self.parameters.entry(parameter).or_default().extend(uses);
    }

    /// The pointers made of places the back end cannot name whose addresses the crate may read,
    /// with where each was made.
    fn made(&self) -> Vec<(&Type, SpanId)> {
        let read = |made: &Type| self.may_be_read(made);
        let placed = parameters::placed(
            &self.parameters,
            read,
            self.handed.iter().map(|(parameter, _, _)| *parameter),
        );
        self.unplaced
            .iter()
            .map(|(made, span)| (made, *span))
            .chain(
                self.handed
                    .iter()
                    .filter(|(parameter, _, _)| placed.contains(parameter))
                    .map(|(_, made, span)| (made, *span)),
            )
            .filter(|(made, _)| read(made))
            .collect()
    }

    /// The pointer to `part` made of no place the back end can name was made through a
    /// reference to `holder`, which keeps where `holder` lies once it is addressed.
    pub fn through(&mut self, holder: Type, part: Type) {
        self.through.push((holder, part));
    }

    /// A place of `changed` is handed to change as `parameter`, a type parameter whose place its
    /// taker keeps.
    pub fn changed(&mut self, changed: Type, parameter: Type) {
        self.changed.push((changed, parameter));
    }

    /// An impl holds a reference to `pointee`, a type its parameters name, as the place it was made
    /// of: code that holds its trait's parameters hands it one so.
    pub fn alike(&mut self, pointee: Type) {
        self.alike.push(pointee);
    }

    /// The types handed to change to code that keeps where they lie, of which the crate may read
    /// the address: a generic read that no instance settles meets any type, and what stands for a
    /// parameter whose place its taker keeps is kept with it, as is what a part whose place is kept
    /// is reached through. With them, those an impl holds as what hands them does.
    pub fn kept(&self) -> Vec<Type> {
        self.changed
            .iter()
            .filter(|(changed, parameter)| {
                self.held.contains(parameter)
                    || self.may_be_read(parameter) && self.may_be_read(changed)
            })
            .map(|(changed, _)| changed.clone())
            .chain(
                self.through
                    .iter()
                    .filter(|(_, part)| self.held.contains(part))
                    .map(|(holder, _)| holder.clone()),
            )
            .chain(self.alike.iter().cloned())
            .collect()
    }

    /// The types of the pointers made of places the back end cannot name whose addresses the crate
    /// may read, and of what they were reached through, which a generation of the crate that
    /// addresses them makes of named places.
    pub fn refused(&self) -> Vec<Type> {
        self.made()
            .into_iter()
            .map(|(made, _)| made.clone())
            .chain(
                self.through
                    .iter()
                    .filter(|(_, part)| self.may_be_read(part))
                    .map(|(holder, _)| holder.clone()),
            )
            .collect()
    }

    /// The types of the pointers made of places the back end cannot name, at the types the crate
    /// instances them at, and whether one of them is of any type.
    pub fn unnamed(&self) -> (Vec<Type>, bool) {
        let made = self
            .unplaced
            .iter()
            .map(|(made, _)| made)
            .chain(self.handed.iter().map(|(_, made, _)| made))
            .chain(self.through.iter().map(|(_, part)| part))
            .chain(self.changed.iter().map(|(changed, _)| changed));
        let mut named = Vec::new();
        let mut any = false;
        for instance in made.flat_map(|made| self.instances.instanced(made)) {
            if instance.mentions_parameters() {
                any = true;
            } else if !named.contains(&instance) {
                named.push(instance);
            }
        }
        (named, any)
    }

    /// Refuses, with `message`, each pointer `krate`, which keeps `addressed`, makes of a place the
    /// back end cannot name whose address it may read, unless a crate it links is yet to be
    /// generated as the program keeps them.
    pub fn check(
        &self,
        (krate, addressed): (&Crate, &Addressed),
        diagnostics: &dyn Diagnostics,
        message: &str,
    ) -> Result<(), String> {
        let made = self.made();
        if made.is_empty() || awaits_source(krate, addressed)? {
            return Ok(());
        }
        for (_, span) in made {
            diagnostics.error(span, message.to_owned());
        }
        Ok(())
    }
}

/// Whether a pointer to `made` may be one to `read`: the same type, an object of the same trait,
/// or types that some arguments of the parameters they mention make the same.
fn meets(read: &Type, made: &Type) -> bool {
    let each = |read: &[Type], made: &[Type]| {
        read.len() == made.len() && read.iter().zip(made).all(|(read, made)| meets(read, made))
    };
    match (read, made) {
        (Type::Parameter(_) | Type::Projection { .. }, _)
        | (_, Type::Parameter(_) | Type::Projection { .. }) => true,
        (Type::TraitObject(read), Type::TraitObject(made)) => read.trait_id == made.trait_id,
        (
            Type::Reference {
                mutable: read_mutable,
                pointee: read,
            },
            Type::Reference {
                mutable: made_mutable,
                pointee: made,
            },
        )
        | (
            Type::RawPointer {
                mutable: read_mutable,
                pointee: read,
            },
            Type::RawPointer {
                mutable: made_mutable,
                pointee: made,
            },
        ) => read_mutable == made_mutable && meets(read, made),
        (Type::Slice(read), Type::Slice(made))
        | (Type::Array { element: read, .. }, Type::Array { element: made, .. }) => {
            meets(read, made)
        }
        (Type::Tuple(read), Type::Tuple(made)) => each(read, made),
        (Type::Adt(read, read_parts, _), Type::Adt(made, made_parts, _)) => {
            read == made && each(read_parts, made_parts)
        }
        (Type::Std(read, read_parts), Type::Std(made, made_parts)) => {
            read == made && each(read_parts, made_parts)
        }
        (Type::Function { .. }, Type::Function { .. }) | (Type::Host(_), Type::Host(_)) => {
            read == made || read.mentions_parameters() || made.mentions_parameters()
        }
        (
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::Adt(..)
            | Type::Std(..)
            | Type::TraitObject(_)
            | Type::Host(_),
            _,
        ) => read == made,
    }
}

#[cfg(test)]
mod tests {
    use super::{Addressed, Addresses, meets};
    use crate::call::TraitId;
    use crate::generics::{GenericArgument, GenericParamId, ParamOwner, Placeholder};
    use crate::std_item::{StdTrait, StdType};
    use crate::symbol::{CrateKey, SpanId};
    use crate::types::{TraitObject, Ty, Type};

    fn parameter() -> Type {
        Type::Parameter(GenericParamId {
            index: 0,
            name: "T".to_owned(),
            is_self: false,
            owner: ParamOwner::Placeholder(Placeholder::ObjectMember),
        })
    }

    fn object(of: StdTrait, argument: Type) -> Type {
        Type::TraitObject(Box::new(TraitObject {
            trait_id: TraitId::Std(of),
            arguments: vec![GenericArgument::Type(argument)],
            associated: Vec::new(),
        }))
    }

    #[test]
    fn a_parameter_meets_any_type() {
        assert!(meets(&parameter(), &Type::Bool));
        assert!(meets(&Type::Bool, &parameter()));
    }

    #[test]
    fn a_type_that_mentions_a_parameter_meets_only_its_own_kind() {
        let generic = object(StdTrait::PartialEq, parameter());
        assert!(!meets(&Type::Bool, &generic));
        assert!(!meets(&object(StdTrait::PartialOrd, parameter()), &generic));
        assert!(meets(&object(StdTrait::PartialEq, Type::Bool), &generic));

        let slice = Type::Slice(Ty::new(parameter()));
        assert!(!meets(&slice, &Type::Str));
        assert!(meets(&slice, &Type::Slice(Ty::new(Type::Char))));
    }

    #[test]
    fn the_parts_of_a_type_decide_where_it_is_generic() {
        let held = |part: Type| Type::Std(StdType::Result, vec![part, parameter()].into());
        assert!(!meets(&held(Type::Bool), &held(Type::Char)));
        assert!(meets(&held(Type::Bool), &held(Type::Bool)));
    }

    #[test]
    fn what_a_part_read_is_reached_through_is_refused_with_it() {
        let span = SpanId {
            krate: CrateKey(0),
            index: 0,
        };
        let mut addresses = Addresses::default();
        addresses.unplaced(Type::Char, span);
        addresses.through(Type::Bool, Type::Char);
        assert!(addresses.refused().is_empty());
        addresses.read(&Type::Char);
        assert_eq!(addresses.refused(), vec![Type::Char, Type::Bool]);
    }
    #[test]
    fn what_is_handed_to_change_where_its_address_may_be_read_is_kept() {
        let span = SpanId {
            krate: CrateKey(0),
            index: 0,
        };
        let mut addresses = Addresses::default();
        addresses.read(&parameter());
        addresses.changed(Type::Bool, parameter());
        assert_eq!(addresses.kept(), vec![Type::Bool]);
        let addressed = Addressed::default()
            .grown(addresses.refused(), addresses.kept())
            .unwrap_or_default();
        assert!(addressed.holds(&Type::Bool));
        // A pointer to one made of no place is not refused, as nothing reads its address.
        let mut next = Addresses::of(&addressed, vec![Type::Char]);
        next.unplaced(Type::Bool, span);
        assert!(next.refused().is_empty());
    }

    #[test]
    fn what_stands_for_a_parameter_whose_place_is_kept_is_kept_with_it() {
        let addressed = Addressed::default()
            .grown(vec![parameter()], Vec::new())
            .unwrap_or_default();
        let mut addresses = Addresses::of(&addressed, vec![Type::Char]);
        addresses.changed(Type::Bool, parameter());
        assert_eq!(addresses.kept(), vec![Type::Bool]);
    }

    #[test]
    fn what_a_kept_part_is_reached_through_is_kept_though_neither_is_read() {
        let kept = Addressed::default()
            .grown(Vec::new(), vec![Type::Bool])
            .unwrap_or_default();
        let mut addresses = Addresses::of(&kept, Vec::new());
        addresses.through(Type::Char, Type::Bool);
        addresses.through(Type::Str, Type::Unit);
        assert_eq!(addresses.kept(), vec![Type::Char]);
        assert!(addresses.refused().is_empty());
    }

    #[test]
    fn what_is_handed_to_change_where_no_read_can_reach_it_is_not_kept() {
        let mut addresses = Addresses::default();
        addresses.read(&Type::Char);
        addresses.changed(Type::Bool, parameter());
        assert!(addresses.kept().is_empty());
    }

    #[test]
    fn a_generic_type_kept_already_is_a_read_of_nothing_else() {
        let span = SpanId {
            krate: CrateKey(0),
            index: 0,
        };
        let addressed = Addressed::default()
            .grown(vec![parameter()], Vec::new())
            .unwrap_or_default();
        let mut addresses = Addresses::of(&addressed, vec![Type::Char]);
        addresses.unplaced(Type::Bool, span);
        assert!(addresses.refused().is_empty());
        addresses.unplaced(parameter(), span);
        assert_eq!(addresses.refused(), vec![parameter()]);
    }
}
