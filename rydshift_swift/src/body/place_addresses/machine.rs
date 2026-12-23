//! Where the places of an async body lie. Its steps are methods of a class of its own, which reach
//! no variable of the function that makes it: the machine keeps storage for the variables and
//! temporaries it holds, as Rust's future holds them, and is handed where each local it borrows
//! of the code around it lies.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use rydshift_ir::symbol::LocalId;

use super::super::Lowering;
use super::super::addressed_references::bound::optional_place;
use super::{raw, unsigned};
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

/// What an async body being lowered names of the places the function around it lays out.
#[derive(Default)]
pub(crate) struct MachinePlaces {
    /// The locals it borrows of the code around it, which lie there.
    borrowed: BTreeSet<LocalId>,
    /// The storage its first step declares: each name and size in bytes.
    own: RefCell<BTreeMap<String, u64>>,
    /// The names of places it is made with.
    handed: RefCell<BTreeSet<String>>,
    /// The names its own statements declare.
    stated: BTreeSet<String>,
    /// Where what each local of the code around it refers to lies.
    known: BTreeMap<LocalId, String>,
    /// The async body around it, if any.
    around: Option<Box<MachinePlaces>>,
}

impl MachinePlaces {
    /// Whether the code around the machine reaches the storage `name` of `local`.
    fn reached_around(&self, declared: bool, local: LocalId, name: &str, size: u64) -> bool {
        match &self.around {
            Some(around) => around.reaches(declared, Some(local), name, size),
            None => declared,
        }
    }

    /// Whether the machine reaches the storage `name`, of `local` or of a temporary, which it
    /// then declares or is handed; `declared` says whether the function around it has storage.
    fn reaches(&self, declared: bool, local: Option<LocalId>, name: &str, size: u64) -> bool {
        if self.stated.contains(name) {
            return true;
        }
        if let Some(local) = local
            && self.borrowed.contains(&local)
        {
            let reached = self.reached_around(declared, local, name, size);
            if reached {
                self.handed.borrow_mut().insert(name.to_owned());
            }
            return reached;
        }
        self.own.borrow_mut().insert(name.to_owned(), size);
        true
    }

    /// The name of where what `local`, a local of the code around the machine, refers to lies.
    fn known_around(&self, local: LocalId) -> Option<String> {
        let name = self.known.get(&local).cloned().or_else(|| {
            self.around
                .as_ref()
                .and_then(|around| around.known_around(local))
        })?;
        self.handed.borrow_mut().insert(name.clone());
        Some(name)
    }
}

impl Lowering<'_, '_> {
    /// Begins an async body that borrows `borrowed` of the code around it.
    pub(crate) fn enter_machine(&mut self, borrowed: BTreeSet<LocalId>) {
        let places = &mut self.place_addresses;
        places.machine = Some(Box::new(MachinePlaces {
            borrowed,
            known: std::mem::take(&mut places.known),
            around: places.machine.take(),
            ..MachinePlaces::default()
        }));
    }

    /// The storage the async body being lowered keeps, which its first step begins with.
    pub(crate) fn machine_storage(&self) -> Vec<Statement> {
        let Some(machine) = &self.place_addresses.machine else {
            return Vec::new();
        };
        machine
            .own
            .borrow()
            .iter()
            .map(|(name, size)| Statement::Let {
                name: name.clone(),
                ty: Some(Runtime::PlaceAddress.ty(Vec::new())),
                value: Some(raw("storage").call(vec![unsigned(*size)])),
            })
            .collect()
    }

    /// Ends the async body begun last: the name and type of each place it is made with.
    pub(crate) fn leave_machine(&mut self) -> Vec<(String, SwiftType)> {
        let Some(machine) = self.place_addresses.machine.take() else {
            return Vec::new();
        };
        let MachinePlaces {
            handed,
            known,
            around,
            ..
        } = *machine;
        self.place_addresses.known = known;
        self.place_addresses.machine = around;
        handed
            .into_inner()
            .into_iter()
            .map(|name| (name, optional_place()))
            .collect()
    }

    /// The storage `name`, of `size` bytes, of `local` or of a temporary, where the code being
    /// lowered reaches it.
    pub(super) fn reached_storage(
        &self,
        local: Option<LocalId>,
        name: &str,
        size: u64,
    ) -> Option<SwiftExpression> {
        let places = &self.place_addresses;
        let reached = match &places.machine {
            Some(machine) => machine.reaches(places.declared, local, name, size),
            None => places.declared,
        };
        reached.then(|| SwiftExpression::name(name))
    }

    /// A statement of the code being lowered declares the storage `name`.
    pub(super) fn state_storage(&mut self, name: &str) {
        if let Some(machine) = &mut self.place_addresses.machine {
            machine.stated.insert(name.to_owned());
        }
    }

    /// Where what `local` refers to lies, where a statement declared that.
    pub(crate) fn known_place(&self, local: LocalId) -> Option<SwiftExpression> {
        let places = &self.place_addresses;
        places
            .known
            .get(&local)
            .cloned()
            .or_else(|| {
                places
                    .machine
                    .as_ref()
                    .and_then(|machine| machine.known_around(local))
            })
            .map(|name| SwiftExpression::name(&name))
    }
}
