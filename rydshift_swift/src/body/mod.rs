//! A function's body as Swift statements.
//!
//! Each expression is lowered as a value (`value`) or into where its value goes (`lower_into`). Rust's
//! blocks, `if`s and loops are expressions, Swift's are statements: one of them is lowered into
//! a variable that holds its value. A lowering gives `None` where control does not reach past
//! what it lowered, a `return`, a `break` or a panic, so nothing after it is written.

mod addressed;
pub(crate) mod addressed_references;
pub(crate) mod adts;
mod arrays;
mod blocks;
mod branches;
mod casts;
mod checked;
mod closures;
mod coercions;
mod compound;
pub(crate) mod expressions;
mod flow;
mod framed;
mod lending;
mod literals;
pub(crate) mod locations;
mod loops;
mod names;
mod operands;
pub(crate) mod operators;
pub(crate) mod owned;
mod parts;
pub(crate) mod patterns;
pub(crate) mod place_addresses;
mod pointer_casts;
mod pointer_comparisons;
pub(crate) mod pointers;
mod raw_boxes;
mod reassigned;
pub(crate) mod references;
mod resume;
mod returns;
pub(crate) mod scope;
mod slice_addresses;
mod spills;
mod storage;
mod suspend;
mod temporaries;
pub(crate) mod within;

use self::addressed_references::standing::Standing;
use crate::generics::crossed::adts::StructCrossing;
use std::collections::{BTreeMap, BTreeSet};

use rydshift_ir::body::{Body, PartStep};
use rydshift_ir::pattern::AlternativesId;
use rydshift_ir::symbol::{LocalId, SpanId, SymbolId, TargetId};
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;
use scope::MachineScope;

/// Where a lowered expression's value goes.
#[derive(Clone)]
pub(crate) enum Dest {
    /// Nowhere: it is computed for its effects.
    Discard,
    /// Out of the function, as what it returns.
    Return,
    /// Into a variable declared before it.
    Assign(SwiftExpression),
}

/// What a `break` or a `continue` of the body leaves: its label, and where a `break` with a
/// value puts it.
struct Target {
    label: String,
    value: Dest,
    /// Whether a `break` leaves it, without which a loop never ends.
    broken: bool,
    /// How deep what owns values was where it began, which a jump to it leaves the rest of.
    depth: owned::Depth,
}

impl SwiftCodegen<'_> {
    /// Registers the proofs `body` holds of the bounds of values held as `Any`: a projection of an
    /// associated type of such a bound is the associated type of the witness the proof gives,
    /// which each projection of it is read through wherever the item's scope is.
    pub(crate) fn register_erased_proofs(&self, body: &Body) {
        let mut erased = self.erased_proofs.borrow_mut();
        for proof in &body.erased {
            if !erased
                .iter()
                .any(|(known, _)| known.trait_ref == proof.trait_ref)
            {
                erased.push((proof.clone(), body.value.span));
            }
        }
    }
}

/// The lowering of one body.
pub(crate) struct Lowering<'ir, 'module> {
    pub(crate) module: &'module SwiftCodegen<'ir>,
    pub(crate) body: &'ir Body,
    /// The item the body is of, whose translation decides what its code does.
    pub(crate) item: SymbolId,
    /// Every name the function's Swift declares, so none is declared twice.
    names: names::Names,
    locals: BTreeMap<LocalId, String>,
    /// The locals the body uses only through the place they refer to, which a parameter of them
    /// may be declared as: `inout` of that place.
    place_only: BTreeSet<LocalId>,
    /// The parameters declared `inout` of the place they refer to, which the body names whole.
    inout_places: BTreeSet<LocalId>,
    /// Local mutable references represented by the Swift place they alias.
    inout_aliases: BTreeMap<LocalId, SwiftExpression>,
    /// The constants the lowering binds itself, which nothing after them can change.
    held: BTreeSet<String>,
    targets: BTreeMap<TargetId, Target>,
    /// The scopes open where lowering is, each with the locals it owns that have drop glue.
    drops: Vec<owned::DropScope>,
    /// What the closure being lowered owns of what it took, by the flag that says it still holds
    /// it: a move clears it, and the closure's drop drops what it still holds.
    captured: BTreeMap<LocalId, String>,
    /// Whether the body being lowered is an async one's, which suspends where it yields.
    pub(crate) suspending: bool,
    /// The locals with glue a `super let` declared, each with the depth of the block it is in:
    /// the block around that one owns it from the statement it is declared in on.
    extended: Vec<(usize, (LocalId, String))>,
    /// The locals nothing names that hold a value of the platform's, which their scope keeps until
    /// it ends.
    released: BTreeSet<LocalId>,
    /// How many blocks lowering is inside.
    depth: usize,
    /// The flag of each part of a local that moves out on its own and has glue, which says the
    /// local still holds it.
    part_flags: BTreeMap<(LocalId, Vec<PartStep>), String>,
    /// The scopes open where lowering is, each with the temporaries with glue made in it.
    temporaries: Vec<temporaries::TemporaryScopeFrame>,
    /// The scope of each `let` being lowered, which owns what it extends to the rest of its
    /// block, by its place among `drops`: the innermost last.
    letting: Vec<usize>,
    /// The Swift names of the locals with glue declared without their value: optionals until
    /// they are given one, each read unwrapped.
    unset: BTreeSet<String>,
    /// The Swift names an async block reads variables of the code around it by, each the `MutRef`
    /// of one.
    lent_locals: BTreeSet<String>,
    /// The Swift names a closure reads a slice it borrows by, each the `MutSlice` of where its
    /// elements lie that the reference it was borrowed through keeps.
    pub(crate) lent_rows: BTreeSet<String>,
    /// Whether each alternative of each or-pattern matched holds, in order: the first that holds
    /// is the one that matched, which says what moved out through it.
    alternatives: BTreeMap<AlternativesId, Vec<SwiftExpression>>,
    /// Whether lowering the current call handed on the caller location it carries.
    pub(crate) caller_consumed: bool,
    /// The name of the location the code being lowered was handed: the function's, or that of
    /// the `#[track_caller]` closure it is the body of.
    pub(crate) caller: String,
    /// The name of the line of the function trait's method the `#[track_caller]` closure being
    /// lowered is called through, where it is the body of one.
    pub(crate) trait_caller: Option<String>,
    machine_scope: Option<MachineScope>,
    /// The variables a call hands `inout` an object of the runtime's in, which the call may hand
    /// a temporary of its own in their place instead.
    pub(crate) passed_objects: BTreeSet<String>,
    /// The structs being crossed to a side of a generic call, innermost last: one met again
    /// inside itself crosses through a local function of its own.
    pub(crate) struct_crossings: Vec<StructCrossing>,
    /// The storage of the body's variables pointers are made of places of, and the places its
    /// reference locals refer to.
    place_addresses: place_addresses::PlaceAddresses,
    /// The locals that keep addressed references (`addressed_references.rs`).
    kept_references: std::cell::RefCell<rydshift_ir::places::KeptReferences>,
    /// Whether the function being lowered gives an addressed reference as its `MutRef`.
    pub(crate) returns_addressed: bool,
    /// The operands of the call being lowered handed as addressed references' `MutRef`s.
    pub(crate) kept_operands: Vec<&'ir rydshift_ir::expression::Expression>,
    /// Those of them handed to a parameter of a function of the crate's, with the parameter.
    pub(crate) operand_parameters: Vec<(
        &'ir rydshift_ir::expression::Expression,
        rydshift_ir::places::Parameter,
    )>,
    /// The parameter the addressed reference being lowered is handed to, where it is one of a
    /// function of the crate's.
    pub(crate) handed_to: Option<rydshift_ir::places::Parameter>,
    /// The parameters of the function being lowered.
    pub(crate) entered: &'ir [rydshift_ir::item::Param],
    /// Whether the callables being handed on are called with values where they take `MutRef`s, as a
    /// method of one of the standard library's traits calls them.
    pub(crate) called_with_values: bool,
    /// Whether what is being lowered is what an island calls of the program's.
    pub(crate) forwarding: bool,
    /// The locals of addressed references that hold the value they refer to
    /// (`addressed_references/`).
    pub(crate) valued: BTreeSet<LocalId>,
    /// The item of the loop whose iterable is being lowered: one of no place is refused where the
    /// item's is read.
    pub(crate) yielding: Option<LocalId>,
    /// The parameter an impl of a function trait takes what it is called with as, a tuple whose
    /// references may have no place.
    pub(crate) called_with: Option<LocalId>,
    /// What stands for the expressions lowered already, which lowering one again reads.
    pub(crate) standing: Vec<Standing<'ir>>,
    /// The closures handed to the standard call being lowered, each with what the call feeds it:
    /// what its receiver yields or holds (`addressed_references/given.rs`).
    pub(crate) std_closures: Vec<(SpanId, Option<Type>)>,
    /// The spans of the references whose places nothing reads: the elements of a tuple
    /// `format_args!` borrows its arguments into, and one a standard trait's object is made over,
    /// whose witnesses take values.
    pub(crate) unread: Vec<SpanId>,
    /// The spans of the standard calls whose text nothing reads the place of: owned at once, or
    /// only formatted (`places::shown_values`).
    pub(crate) shown: Vec<SpanId>,
}

impl<'ir, 'module> Lowering<'ir, 'module> {
    pub(crate) fn new(module: &'module SwiftCodegen<'ir>, body: &'ir Body, item: SymbolId) -> Self {
        module.register_erased_proofs(body);
        let mut names = names::Names::default();
        let place_addresses = place_addresses::PlaceAddresses::of(
            body,
            &mut names,
            (
                &|pointee| module.addressed_pointee(pointee) || module.addressed_slice(pointee),
                &|pointee| module.addressed_pointee(pointee),
            ),
        );
        Lowering {
            module,
            body,
            item,
            names,
            locals: BTreeMap::new(),
            place_only: lending::clean_parameters(module, body),
            inout_places: BTreeSet::new(),
            inout_aliases: BTreeMap::new(),
            held: BTreeSet::new(),
            targets: BTreeMap::new(),
            drops: Vec::new(),
            captured: BTreeMap::new(),
            suspending: false,
            released: BTreeSet::new(),
            extended: Vec::new(),
            depth: 0,
            part_flags: BTreeMap::new(),
            temporaries: Vec::new(),
            letting: Vec::new(),
            unset: BTreeSet::new(),
            lent_locals: BTreeSet::new(),
            lent_rows: BTreeSet::new(),
            alternatives: BTreeMap::new(),
            caller_consumed: false,
            caller: locations::CALLER.to_owned(),
            trait_caller: None,
            machine_scope: None,
            passed_objects: BTreeSet::new(),
            struct_crossings: Vec::new(),
            place_addresses,
            kept_references: std::cell::RefCell::default(),
            returns_addressed: false,
            kept_operands: Vec::new(),
            operand_parameters: Vec::new(),
            handed_to: None,
            entered: &[],
            called_with_values: false,
            forwarding: false,
            valued: BTreeSet::new(),
            standing: Vec::new(),
            yielding: None,
            called_with: None,
            std_closures: Vec::new(),
            unread: rydshift_ir::places::formatted_elements(body),
            shown: rydshift_ir::places::shown_values(body),
        }
    }

    /// Whether the parameter `local` can be declared the Swift `inout` place itself, and so
    /// declares it.
    pub(crate) fn declare_inout_place(&mut self, local: LocalId) -> bool {
        let place_only = self.place_only.contains(&local);
        if place_only {
            self.inout_places.insert(local);
        }
        place_only
    }

    /// Whether `local` is a parameter declared the Swift `inout` place itself.
    pub(crate) fn inout_place(&self, local: LocalId) -> bool {
        self.inout_places.contains(&local)
    }

    pub(crate) fn declare_inout_alias(&mut self, local: LocalId, place: SwiftExpression) {
        self.inout_aliases.insert(local, place);
    }

    pub(crate) fn inout_alias(&self, local: LocalId) -> Option<SwiftExpression> {
        self.inout_aliases.get(&local).cloned()
    }

    pub(crate) fn set_machine_scope(&mut self, scope: MachineScope) {
        self.machine_scope = Some(scope);
    }

    /// What a scope's `catch` runs, `cleanup` the destructors it runs while `panic` unwinds
    /// through it, then the panic goes on. In an async body the drop of its future unwinds it
    /// too, where a destructor's panic goes on in its place (`Panics.unwound`).
    pub(crate) fn unwinding_catch(&self, panic: &str, cleanup: Vec<Statement>) -> Vec<Statement> {
        let arguments = vec![
            SwiftExpression::Name(panic.to_owned()),
            SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: SwiftType::unit(),
                body: cleanup,
            },
        ];
        if self.suspending {
            return vec![Statement::Throw(
                Runtime::Panics.value().member("unwound").call(arguments),
            )];
        }
        vec![
            Statement::Expression(Runtime::Panics.value().member("unwinding").call(arguments)),
            Statement::Throw(SwiftExpression::Name(panic.to_owned())),
        ]
    }

    /// A name for `wanted` that nothing in the function declares yet.
    pub(crate) fn fresh(&mut self, wanted: &str) -> String {
        self.names.fresh(wanted)
    }

    /// Declares the Swift name of `local`, bound at `span`.
    pub(crate) fn declare(&mut self, local: LocalId, span: SpanId) -> String {
        let wanted = match self.body.local(local) {
            // A parameter a wildcard takes is still owned, and dropped, by its name.
            Some(declared) if declared.name == "_" => "ignored".to_owned(),
            Some(declared) => declared.name.clone(),
            None => {
                self.module.error(
                    span,
                    "rydshift: a binding of a local its body does not declare",
                );
                "local".to_owned()
            }
        };
        let name = self.fresh(&wanted);
        self.locals.insert(local, name.clone());
        name
    }

    /// Declares `local` again under a fresh name like `name`, which it is read by from now on.
    pub(crate) fn redeclare(&mut self, local: LocalId, name: &str) -> String {
        let renamed = self.fresh(name);
        self.locals.insert(local, renamed.clone());
        renamed
    }

    /// Whether `local` is a Swift variable: Rust changes its value in place, or assigns to it as
    /// itself where it is an object of the runtime's, which changes in place through itself.
    pub(crate) fn variable(&self, local: LocalId) -> bool {
        let Some(declared) = self.body.local(local) else {
            return false;
        };
        let Some(changes) = self.module.context.changes.get(&self.item) else {
            return declared.mutable;
        };
        declared.mutable
            && if mutable_reference_is_object(&declared.ty) {
                changes.assigned(local) && declared.usage.storage.is_none()
            } else {
                changes.changed(local)
            }
    }

    /// Whether anything in the body names `local`.
    pub(crate) fn mentioned(&self, local: LocalId) -> bool {
        self.module
            .context
            .changes
            .get(&self.item)
            .is_none_or(|changes| changes.mentioned(local))
    }

    /// Whether a closure's copy of `local`, which it took by value, is a Swift variable.
    pub(crate) fn copy_variable(&self, local: LocalId) -> bool {
        let Some(declared) = self.body.local(local) else {
            return false;
        };
        let Some(changes) = self.module.context.changes.get(&self.item) else {
            return declared.mutable;
        };
        if mutable_reference_is_object(&declared.ty) {
            changes.copy_assigned(local)
        } else {
            changes.copy_changed(local)
        }
    }

    /// The Swift name `local` is read by while `name` holds it, and the one it was read by.
    pub(crate) fn rename(&mut self, local: LocalId, name: String) -> Option<String> {
        self.locals.insert(local, name)
    }

    /// Restores `previous` as the name `local` is read by.
    pub(crate) fn restore(&mut self, local: LocalId, previous: Option<String>) {
        match previous {
            Some(name) => {
                self.locals.insert(local, name);
            }
            None => {
                self.locals.remove(&local);
            }
        }
    }

    /// The Swift name of `local`, which a binding declared.
    pub(crate) fn local(&self, local: LocalId, span: SpanId) -> Option<String> {
        let name = self.locals.get(&local).cloned();
        if name.is_none() {
            self.module.error(
                span,
                "rydshift: a local read before the Swift back end declared it",
            );
        }
        name
    }

    /// How the local the Swift name `name` holds is read: unwrapped, where it was declared
    /// without its value, and through its place, where an async block was made with that.
    pub(crate) fn local_read(&self, name: String) -> SwiftExpression {
        if self.unset.contains(&name) {
            return SwiftExpression::Forced(Box::new(SwiftExpression::Name(name)));
        }
        if self.lent_locals.contains(&name) {
            return SwiftExpression::Name(name).member("value");
        }
        if self.lent_rows.contains(&name) {
            return SwiftExpression::Name(name).member("shared");
        }
        SwiftExpression::Name(name)
    }

    /// The Swift type of `ty`, reported at `span` when it has none.
    pub(crate) fn ty(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        self.module.swift_type(ty, Some(span))
    }

    /// The Swift type of `ty` where Swift is told it rather than inferring it: a value declared
    /// before what it holds is made, or a closure's parameter. An opaque type is named only by
    /// the declaration that gives it, so one there is reported at `span`.
    pub(crate) fn named_ty(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        let named = self.ty(ty, span)?;
        if named.holds_opaque() {
            self.module.error(
                span,
                "rydshift: Swift cannot name the opaque type a value here is of, which only the declaration that gives it names: bind the value where it is made",
            );
            return None;
        }
        Some(named)
    }

    /// The static member a constant or a static of the crate is.
    pub(crate) fn constant_path(&self, symbol: SymbolId, span: SpanId) -> Option<SwiftExpression> {
        let context = self.module.context;
        let Some(path) = context.index.path(context.krate, symbol) else {
            self.module
                .error(span, "rydshift: a constant with no path to it");
            return None;
        };
        SwiftExpression::qualified(&path)
    }

    pub(crate) fn label(&mut self) -> String {
        self.fresh("block")
    }
}
