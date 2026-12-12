//! The TypeScript back end: the only code that builds an oxc tree, and the only code that
//! knows what generated TypeScript looks like or what `@rydshift/mirror` calls things.

mod awaits;
mod body;
mod calls;
mod capabilities;
pub mod conformance;
mod decisions;
mod drops;
pub(crate) mod expressions;
mod format;
mod generation;
mod host;
mod imports;
mod index;
mod island;
mod items;
pub(crate) mod js;
mod kernels;
mod layouts;
mod locations;
mod lowering;
mod module;
pub(crate) mod names;
mod naming;
mod package;
mod paths;
mod patterns;
mod place;
mod prologue;
mod reexports;
mod references;
mod rejections;
mod runtime;
mod std_locations;
mod tabled_layouts;
mod types;
mod untranslated;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use decisions::{ItemDecisions, TsProgram};
use drops::temporaries::{Holder, TemporaryFrame};
use host::worker_modules;
use index::CrateIndex;
use island::{has_island, island_loader};
use js::Js;
use kernels::KernelUse;
use names::NameScope;
use naming::Naming;
use naming::records::RecordForm;
use oxc_allocator::Allocator;
use oxc_ast::ast::Statement;
use paths::module_file;
use runtime::RuntimeValue;
use runtime::types::RuntimeType;
use rydshift_ir::backend::{
    BuiltIsland, Capabilities, Codegen, Described, Diagnostics, GeneratedCrate, Items, OutputFile,
    Package,
};
use rydshift_ir::body::{Body, PartStep};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::{GenericParamId, TraitRef};
use rydshift_ir::pattern::AlternativesId;
use rydshift_ir::plugin::Islands;
use rydshift_ir::symbol::{CrateKey, LocalId, SpanId, SymbolId, TargetId};
use rydshift_ir::types::Type;
use rydshift_ir::{Crate, Module};

/// The TypeScript output language, for a build that opted in to islands or not.
pub struct TypeScript {
    pub islands: Islands,
}

/// An index or count as the number literal that holds it. Exact below 2^53, which every index
/// into generated code is.
pub fn index_number(index: usize) -> f64 {
    u32::try_from(index)
        .map(f64::from)
        .unwrap_or_else(|_| index.to_string().parse().unwrap_or_default())
}

impl Codegen for TypeScript {
    fn capabilities(&self) -> Result<Capabilities, String> {
        Ok(capabilities::capabilities(self.islands))
    }

    fn check_island(&self, island: &BuiltIsland<'_>) -> Result<(), String> {
        island::check::check_island(island)
    }

    fn package(&self, package: &Package<'_>) -> Result<Described, String> {
        package::package(package)
    }

    fn transpile_crate(
        &self,
        mut krate: Crate,
        diagnostics: &dyn Diagnostics,
        items: &Items,
    ) -> Result<GeneratedCrate, String> {
        let program = TsProgram::of(&krate.program)?;
        let decisions = ItemDecisions::of(&krate.decisions)?;
        let island_file = paths::island_file(&krate);
        lowering::lower(&mut krate, program.integers)?;
        let krate = &krate;
        let modules: Vec<&Module> = krate.all_modules()?.collect();
        let naming = Naming::of(krate, &modules);
        let index = CrateIndex::of(&modules);
        let context = CrateContext {
            krate,
            program: &program,
            decisions: &decisions,
            naming: &naming,
            index: &index,
            diagnostics,
            items,
            function_values: host::functions::crate_function_values(&index, krate, items),
            kernels: KernelUse::new(self.islands),
            addresses: RefCell::default(),
        };
        let mut files: Vec<OutputFile> = krate
            .modules
            .iter()
            .filter(|module| {
                module
                    .items
                    .iter()
                    .any(|item| items.includes(item.symbol()))
                    || matches!(items, Items::All)
            })
            .filter_map(|module| {
                let allocator = Allocator::default();
                let codegen = TsCodegen::new(&context, module, &allocator);
                let program = codegen.generate_module();
                // A module with something that could not be generated gets no file.
                (!codegen.failed.get()).then(|| OutputFile {
                    path: module_file(krate, module),
                    code: oxc_codegen::Codegen::new().build(&program).code,
                })
            })
            .collect();
        context
            .addresses
            .borrow()
            .check(diagnostics, expressions::place_addresses::UNPLACED);
        if has_island(krate) {
            files.push(island_loader(krate, &program));
        }
        let tabled = tabled_layouts::tabled_layouts_module(&context);
        files.extend(std_locations::std_locations_module(
            krate,
            &program,
            tabled.is_some(),
        )?);
        files.extend(tabled);
        files.extend(worker_modules(&context));
        files.extend(host::functions::registrations_module(&context));
        context.kernels.note_ported(diagnostics);
        Ok(GeneratedCrate { files, island_file })
    }
}

/// The conventions generated code is named and called by. A published translation is imported
/// only by code generated by the same ones: raise it whenever how generated code names or
/// calls what another crate generated changes.
const CONVENTIONS: u32 = 1;

/// What every module of a crate is generated with.
struct CrateContext<'ir> {
    krate: &'ir Crate,
    /// What the program decides of how TypeScript is written.
    program: &'ir TsProgram,
    /// What each item is translated with.
    decisions: &'ir ItemDecisions,
    naming: &'ir Naming,
    index: &'ir CrateIndex<'ir>,
    diagnostics: &'ir dyn Diagnostics,
    /// Which items of the crate are generated.
    items: &'ir Items,
    /// The functions of no type parameters the crate makes values of, each registered by the
    /// module that declares it.
    function_values: Vec<SymbolId>,
    kernels: KernelUse,
    /// The pointers made of places that cannot be named, and what those whose addresses are read
    /// point at.
    addresses: RefCell<rydshift_ir::places::Addresses>,
}

/// The parameter that carries a bound's record.
struct BoundDictionary {
    name: String,
    /// The trait the record is of.
    trait_id: TraitId,
}

/// The code generator of one module.
pub struct TsCodegen<'ir, 'a> {
    krate: &'ir Crate,
    /// What the program decides of how TypeScript is written.
    program: &'ir TsProgram,
    /// What each item is translated with.
    decisions: &'ir ItemDecisions,
    /// Which items of the crate are generated.
    items: &'ir Items,
    module: &'ir Module,
    naming: &'ir Naming,
    index: &'ir CrateIndex<'ir>,
    diagnostics: &'ir dyn Diagnostics,
    /// What `CrateContext::function_values` holds.
    function_values: &'ir [SymbolId],
    kernels: &'ir KernelUse,
    addresses: &'ir RefCell<rydshift_ir::places::Addresses>,
    /// The storage of the body being generated (`expressions/place_addresses.rs`).
    place_addresses: RefCell<expressions::place_addresses::PlaceAddresses>,
    /// Whether anything in this module could not be generated.
    failed: Cell<bool>,
    js: Js<'a>,
    runtime_values: RefCell<BTreeSet<RuntimeValue>>,
    runtime_types: RefCell<BTreeSet<RuntimeType>>,
    /// Items of other modules this one refers to, with the name each is imported under.
    imports: RefCell<BTreeMap<SymbolId, String>>,
    /// Types of other modules this one refers to, with the name each is imported under.
    type_imports: RefCell<BTreeMap<SymbolId, String>>,
    /// Record types of traits of other modules this one refers to, with the name each is
    /// imported under.
    record_imports: RefCell<BTreeMap<(SymbolId, RecordForm), String>>,
    /// Interfaces of the types impls of other modules give, by impl and exported name, with the
    /// name each is imported under.
    lambda_imports: RefCell<BTreeMap<(SymbolId, String), String>>,
    /// The projections each trait's record types are generic over, after its parameters.
    record_parameters: RefCell<HashMap<SymbolId, std::rc::Rc<Vec<Type>>>>,
    /// The objects of the associated types of traits and bounds (`items/types_objects`).
    types: items::types_objects::TypesState,
    /// The records declared unfilled before every record (`generation.rs`).
    unfilled: generation::Unfilled<'a>,
    /// The traits whose record types are being written out at a bound, outermost first, inside
    /// which a record of one of them again is named.
    written_out_records: RefCell<Vec<SymbolId>>,
    /// The name the crate's island is imported under, once a function of the module reaches it.
    island_local: RefCell<Option<String>>,
    /// The name the island of each crate it links is imported under, once a value the module
    /// drops or copies is one that crate's island keeps.
    linked_islands: RefCell<BTreeMap<CrateKey, String>>,
    /// The body of the function being generated.
    body: Cell<Option<&'ir Body>>,
    /// The item being generated, whose translation decides what its code does.
    item: Cell<Option<SymbolId>>,
    /// Whether types are written as the runtime holds a value, its integers held as `Exact`
    /// holds them.
    runtime_held: Cell<bool>,
    /// The names bound in the function being generated, on top of the module's.
    names: RefCell<NameScope>,
    /// The name each local of the function being generated is emitted under.
    locals: RefCell<HashMap<LocalId, String>>,
    /// In a constant computed at other arguments than its item's own parameters, the name of what
    /// each is given (`expressions/computed.rs`).
    given_constants: RefCell<HashMap<GenericParamId, String>>,
    /// The arguments of each `format_args!` a template is made of, by the local they are bound to.
    template_arguments: RefCell<HashMap<LocalId, Vec<Expression>>>,
    /// Live flags for locals whose value may have moved or not yet been assigned.
    drop_flags: RefCell<HashMap<LocalId, String>>,
    /// Flags that say a part of a local has moved out on its own.
    part_flags: RefCell<HashMap<(LocalId, Vec<PartStep>), String>>,
    /// The variable each or-pattern a part moves through keeps the alternative that matched in.
    matched_alternatives: RefCell<HashMap<AlternativesId, String>>,
    /// The dictionary parameter of each bound of the item being generated, by the bound's index.
    proof_dictionaries: RefCell<HashMap<usize, BoundDictionary>>,
    projections: types::known::KnownProjections,
    projection_names: RefCell<HashMap<Type, String>>,
    /// The keys of the projections named that a method's own bound introduces, which the records
    /// of the method's trait are generic over whatever the type it is written at gives them.
    bound_names: RefCell<HashSet<Type>>,
    /// While the interface of an impl's value of a generic associated type is written, the
    /// position of each type parameter of the value's own among the arguments it reads.
    lambda_arguments: RefCell<HashMap<GenericParamId, usize>>,
    /// The value each impl in scope gives a type generic over types of its own, by the projection
    /// as TypeScript tells it apart, with the parameters of its own it names.
    family_values: RefCell<HashMap<Type, (Vec<GenericParamId>, Type)>>,
    /// The parameter a type's declaration, or its glue, declares for each projection it names,
    /// by the projection as it is: a type generic over types of its own is applied to its
    /// arguments there, as what a use hands is too.
    applied_names: RefCell<HashMap<Type, String>>,
    /// Type parameters written under another name than their own where they are in scope:
    /// a provided method's, in a member of an impl's record whose parameters have the name.
    renamed_parameters: RefCell<HashMap<GenericParamId, String>>,
    /// Whether an island function's binding is written, whose slice of values the island keeps
    /// is where they are rather than a slice of handles.
    island_signature: Cell<bool>,
    callable_parameters: RefCell<HashMap<GenericParamId, Type>>,
    /// While a proxy's method is forwarded, each slot's type and its holder's codec, by member.
    slot_codecs: RefCell<Vec<(Type, String, &'static str)>>,
    /// Whether calls through callable type parameters take Rust's caller locations.
    located_callable_parameters: Cell<bool>,
    /// The result parameter and accumulated type of an `Iterator::try_fold` override.
    try_fold: RefCell<Option<(GenericParamId, Type)>>,
    /// The parameter that holds the drop glue of each type parameter in scope. Inside the
    /// glue function of a type, also of each associated type that the type mentions.
    parameter_glue: RefCell<HashMap<Type, String>>,
    /// The parameter that holds the message codec of each type the item is handed one of.
    parameter_codecs: RefCell<HashMap<Type, String>>,
    /// The types the item being written looks the codec of up in the program's table.
    tabled_codecs: RefCell<HashMap<Type, rydshift_ir::layout::ComposedIdentity>>,
    /// The records whose codecs are being written, outermost first, each with the name a codec
    /// of its own type inside it refers back to it by and whether one did.
    writing_records: RefCell<Vec<island::wire::records::WritingRecord>>,
    /// The module's codec of each struct and enum that crosses to its island, by its type, and
    /// the declarations of them (`island/wire/records.rs`).
    island_codecs: RefCell<HashMap<Type, String>>,
    island_codec_statements: RefCell<Vec<Statement<'a>>>,
    /// Whether the codec being written reads what only the function it is written in holds.
    codec_scoped: Cell<bool>,
    /// The bounds of the item being generated, in the order of their dictionaries.
    bounds: RefCell<Vec<TraitRef>>,
    /// The loops and labelled blocks a `break` can leave, and where each delivers its value.
    break_targets: RefCell<HashMap<TargetId, (String, body::Dest)>>,
    /// Where statements go: the innermost open statement list last.
    sinks: RefCell<Vec<Vec<Statement<'a>>>>,
    /// For each open statement list past the first, the constant each closed proof's record is
    /// declared in there, by the proof's place (`calls/records/shared.rs`).
    shared_records: RefCell<Vec<HashMap<usize, (Proof, String)>>>,
    /// Whether each proof met is closed, by its place, which the proof held keeps its own.
    closed_proofs: RefCell<HashMap<usize, (Proof, bool)>>,
    drop_glue_names: RefCell<HashMap<Type, String>>,
    drop_glue_statements: RefCell<Vec<Statement<'a>>>,
    /// Named types and conversion functions for recursive values crossing the web boundary.
    recursive_statements: RefCell<Vec<Statement<'a>>>,
    /// What registers each trait object a worker's message can copy, by its place's key, and
    /// each closure made a function pointer the module hoists, and the keys registered
    /// (`expressions/coercions/copies.rs`).
    object_registrations: RefCell<Vec<Statement<'a>>>,
    registered_objects: RefCell<Vec<String>>,
    /// The closures made function pointers the module hoists, by their place's key, each with
    /// the constant it is.
    hoisted_pointers: RefCell<Vec<(String, String)>>,
    /// The closure a worker's message may hold being made by its module's function of what it
    /// captured, and what that function hands it (`expressions/closures/crossing.rs`).
    closure_supply: RefCell<Option<expressions::closures::ClosureSupply>>,
    /// What turns back, as the call being made ends, what its arguments lent turned for generic
    /// code that takes values of the program's as functions (`expressions/program_callables/`).
    lent_restores: RefCell<Vec<Statement<'a>>>,
    /// The structs and enums whose fields are being turned for generic code, outermost first.
    converting_adts: RefCell<Vec<expressions::program_callables::fields::Converting>>,
    /// Whether a type held as another declares it holds a mutable reference generic code makes.
    reference_holders: RefCell<expressions::program_callables::references::Holders>,
    /// The callables written as arguments of the standard library's functions, which hand them
    /// references as the caller holds them.
    standard_callables: RefCell<HashSet<SpanId>>,
    recursive_types: RefCell<BTreeMap<SymbolId, String>>,
    /// The traits whose objects name their vtable by the trait's alias
    /// (`items/dictionaries/named.rs`).
    named_vtables: std::cell::OnceCell<std::collections::BTreeSet<SymbolId>>,
    recursive_to_platform: RefCell<BTreeMap<SymbolId, String>>,
    recursive_from_platform: RefCell<BTreeMap<SymbolId, String>>,
    next_drop_glue: Cell<usize>,
    locations: RefCell<locations::ModuleLocations<'a>>,
    /// Whether the call being lowered handed on the location Rust hands what it calls.
    caller_consumed: Cell<bool>,
    /// Whether the body being generated is a `#[track_caller]` async body's.
    resumed_caller: Cell<bool>,
    /// The open scopes that drop temporaries, innermost last.
    temporary_frames: RefCell<Vec<TemporaryFrame>>,
    /// The ranges the standard call being lowered takes by value and drops once it returns,
    /// where one is being lowered.
    consumed_ranges: RefCell<Option<Vec<calls::range_bounds::ConsumedRange>>>,
    /// Per open block statement, the temporaries it extends to the rest of its block.
    block_temporaries: RefCell<Vec<Vec<Holder>>>,
    /// One fallback scope for each function or closure body being generated, innermost last.
    root_temporary_holders: RefCell<Vec<Vec<Holder>>>,
    /// Whether types are being written for the inside of a fat pointer, where a trait object
    /// is the concrete value.
    erase_dyn: Cell<bool>,
    /// Whether types are written of what any code may hand: see `taken_type`.
    either_references: Cell<bool>,
    /// The trait objects whose vtable's type is being written, which a record in it takes as
    /// whatever value the object was made of.
    erased_objects: RefCell<Vec<Type>>,
    /// Whether a pattern binds for a guard, which borrows what it binds until it passes, so the
    /// binding owns nothing to drop yet.
    guarded_bindings: Cell<bool>,
    /// The binding that formats the trait object inside the wrappers of a fat pointer, while
    /// the record of those wrappers is being built.
    dyn_record: RefCell<Option<String>>,
    /// The records being built that a record they hold refers back to (`Recurrence::Enclosing`),
    /// innermost last, each by the trait and types it proves and the binding it is made as.
    knots: RefCell<Vec<(rydshift_ir::generics::TraitRef, String)>>,
    /// The code is written into a file beside the module's own, a worker's module, which
    /// imports what the module declares as any other module does.
    beside: Cell<bool>,
}

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    fn new(context: &'ir CrateContext<'ir>, module: &'ir Module, allocator: &'a Allocator) -> Self {
        TsCodegen {
            krate: context.krate,
            program: context.program,
            decisions: context.decisions,
            module,
            naming: context.naming,
            index: context.index,
            diagnostics: context.diagnostics,
            items: context.items,
            function_values: &context.function_values,
            kernels: &context.kernels,
            addresses: &context.addresses,
            place_addresses: RefCell::default(),
            failed: Cell::new(false),
            js: Js::new(allocator),
            runtime_values: RefCell::default(),
            runtime_types: RefCell::default(),
            imports: RefCell::default(),
            type_imports: RefCell::default(),
            record_imports: RefCell::default(),
            lambda_imports: RefCell::default(),
            record_parameters: RefCell::default(),
            types: items::types_objects::TypesState::default(),
            unfilled: generation::Unfilled::default(),
            written_out_records: RefCell::default(),
            island_local: RefCell::default(),
            linked_islands: RefCell::default(),
            body: Cell::new(None),
            item: Cell::new(None),
            runtime_held: Cell::new(false),
            names: RefCell::new(
                context
                    .naming
                    .scopes
                    .get(&module.id)
                    .map(|parent| names::NameScope::child(std::rc::Rc::clone(parent)))
                    .unwrap_or_default(),
            ),
            locals: RefCell::default(),
            given_constants: RefCell::default(),
            template_arguments: RefCell::default(),
            drop_flags: RefCell::default(),
            part_flags: RefCell::default(),
            matched_alternatives: RefCell::default(),
            proof_dictionaries: RefCell::default(),
            projections: types::known::KnownProjections::default(),
            projection_names: RefCell::default(),
            bound_names: RefCell::default(),
            lambda_arguments: RefCell::default(),
            family_values: RefCell::default(),
            applied_names: RefCell::default(),
            renamed_parameters: RefCell::default(),
            island_signature: Cell::new(false),
            callable_parameters: RefCell::default(),
            slot_codecs: RefCell::default(),
            located_callable_parameters: Cell::new(true),
            try_fold: RefCell::new(None),
            parameter_glue: RefCell::default(),
            parameter_codecs: RefCell::default(),
            tabled_codecs: RefCell::default(),
            writing_records: RefCell::default(),
            island_codecs: RefCell::default(),
            island_codec_statements: RefCell::default(),
            codec_scoped: Cell::new(false),
            bounds: RefCell::default(),
            break_targets: RefCell::default(),
            sinks: RefCell::new(vec![Vec::new()]),
            shared_records: RefCell::default(),
            closed_proofs: RefCell::default(),
            drop_glue_names: RefCell::default(),
            drop_glue_statements: RefCell::default(),
            recursive_statements: RefCell::default(),
            object_registrations: RefCell::default(),
            registered_objects: RefCell::default(),
            hoisted_pointers: RefCell::default(),
            closure_supply: RefCell::default(),
            lent_restores: RefCell::default(),
            converting_adts: RefCell::default(),
            reference_holders: RefCell::default(),
            standard_callables: RefCell::default(),
            recursive_types: RefCell::default(),
            named_vtables: std::cell::OnceCell::new(),
            recursive_to_platform: RefCell::default(),
            recursive_from_platform: RefCell::default(),
            next_drop_glue: Cell::new(0),
            locations: RefCell::default(),
            caller_consumed: Cell::new(false),
            resumed_caller: Cell::new(false),
            temporary_frames: RefCell::default(),
            consumed_ranges: RefCell::default(),
            block_temporaries: RefCell::default(),
            root_temporary_holders: RefCell::default(),
            erase_dyn: Cell::new(false),
            either_references: Cell::new(false),
            erased_objects: RefCell::default(),
            guarded_bindings: Cell::new(false),
            beside: Cell::new(false),
            dyn_record: RefCell::default(),
            knots: RefCell::default(),
        }
    }
}
