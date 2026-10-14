//! The TypeScript back end: the only code that builds an oxc tree, and the only code that
//! knows what generated TypeScript looks like or what `@rydshift/mirror` calls things.

mod body;
mod calls;
mod capabilities;
mod drops;
pub(crate) mod expressions;
mod format;
mod index;
mod items;
pub(crate) mod js;
pub(crate) mod names;
mod naming;
mod paths;
mod patterns;
mod place;
mod runtime;
mod types;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};

use oxc_allocator::Allocator;
use oxc_ast::ast::{Expression as JsExpression, Program, SourceType, Statement, TSType};
use oxc_span::SPAN;

use crate::codegen::traits::{Backend, Capabilities, Codegen, Diagnostics, OutputFile};
use crate::ir::adt::Adt;
use crate::ir::body::{Block, Body, PartStep, Statement as IrStatement};
use crate::ir::call::Proof;
use crate::ir::expression::Expression;
use crate::ir::generics::{GenericParamId, TraitRef};
use crate::ir::item::{Constant, Function, Impl, Trait, TypeAlias};
use crate::ir::pattern::Pattern;
use crate::ir::symbol::{LocalId, LoopId, ModuleId, SpanId, SymbolId};
use crate::ir::types::Type;
use crate::ir::{Crate, CrateKind, Module};
use drops::temporaries::{Holder, TemporaryFrame, WaitingOperand};
use index::CrateIndex;
use js::Js;
use names::NameScope;
use naming::Naming;
use paths::{module_file, relative_specifier};
use runtime::process::ProcessMethod;
use runtime::{RUNTIME_MODULE, RuntimeType, RuntimeValue};

pub use capabilities::Wasm;

/// The TypeScript output language.
pub struct TypeScript {
    pub wasm: Wasm,
}

/// An index or count as the number literal that holds it. Exact below 2^53, which every index
/// into generated code is.
pub fn index_number(index: usize) -> f64 {
    index.to_string().parse().unwrap_or_default()
}

impl Backend for TypeScript {
    fn capabilities(&self) -> Capabilities {
        capabilities::capabilities(self.wasm)
    }

    fn generate_crate(&self, krate: &Crate, diagnostics: &dyn Diagnostics) -> Vec<OutputFile> {
        let naming = Naming::of(krate);
        let index = CrateIndex::of(krate);
        krate
            .modules
            .iter()
            .filter_map(|module| {
                let allocator = Allocator::default();
                let codegen =
                    TsCodegen::new(krate, module, &naming, &index, diagnostics, &allocator);
                let program = codegen.generate_module();
                // A module with something that could not be generated gets no file.
                (!codegen.failed.get()).then(|| OutputFile {
                    path: module_file(krate, module),
                    code: oxc_codegen::Codegen::new().build(&program).code,
                })
            })
            .collect()
    }
}

/// The code generator of one module.
/// The parameter that carries a bound's record.
struct BoundDictionary {
    name: String,
}

pub struct TsCodegen<'ir, 'a> {
    krate: &'ir Crate,
    module: &'ir Module,
    naming: &'ir Naming,
    index: &'ir CrateIndex<'ir>,
    diagnostics: &'ir dyn Diagnostics,
    /// Whether anything in this module could not be generated.
    failed: Cell<bool>,
    js: Js<'a>,
    runtime_values: RefCell<BTreeSet<RuntimeValue>>,
    runtime_types: RefCell<BTreeSet<RuntimeType>>,
    /// Items of other modules this one refers to, with the name each is imported under.
    imports: RefCell<BTreeMap<SymbolId, String>>,
    /// Types of other modules this one refers to, with the name each is imported under.
    type_imports: RefCell<BTreeMap<SymbolId, String>>,
    /// The body of the function being generated.
    body: Cell<Option<&'ir Body>>,
    /// The names bound in the function being generated, on top of the module's.
    names: RefCell<NameScope>,
    /// The name each local of the function being generated is emitted under.
    locals: RefCell<HashMap<LocalId, String>>,
    /// Live flags for locals whose value may have moved or not yet been assigned.
    drop_flags: RefCell<HashMap<LocalId, String>>,
    /// Flags that say a part of a local has moved out on its own.
    part_flags: RefCell<HashMap<(LocalId, Vec<PartStep>), String>>,
    /// The dictionary parameter of each bound of the item being generated, by the bound's index.
    proof_dictionaries: RefCell<HashMap<usize, BoundDictionary>>,
    projections: RefCell<HashMap<Type, Type>>,
    projection_names: RefCell<HashMap<Type, String>>,
    callable_parameters: RefCell<HashMap<GenericParamId, Type>>,
    /// The parameter that holds the drop glue of each type parameter in scope. Inside the
    /// glue function of a type, also of each associated type that the type mentions.
    parameter_glue: RefCell<HashMap<Type, String>>,
    /// The bounds of the item being generated, in the order of their dictionaries.
    bounds: RefCell<Vec<TraitRef>>,
    /// Active loops and the destination receiving each loop's break value.
    loops: RefCell<HashMap<LoopId, (String, body::Dest)>>,
    /// Where statements go: the innermost open statement list last.
    sinks: RefCell<Vec<Vec<Statement<'a>>>>,
    drop_glue_names: RefCell<HashMap<Type, String>>,
    drop_glue_statements: RefCell<Vec<Statement<'a>>>,
    next_drop_glue: Cell<usize>,
    /// The open scopes that drop temporaries, innermost last.
    temporary_frames: RefCell<Vec<TemporaryFrame>>,
    /// Per open block statement, the temporaries it extends to the rest of its block.
    block_temporaries: RefCell<Vec<Vec<Holder>>>,
    /// The operands that own a value while later operands run, innermost last.
    waiting_operands: RefCell<Vec<WaitingOperand>>,
    /// Whether types are being written for the inside of a fat pointer, where a trait object
    /// is the concrete value.
    erase_dyn: Cell<bool>,
    /// The binding that formats the trait object inside the wrappers of a fat pointer, while
    /// the record of those wrappers is being built.
    dyn_record: RefCell<Option<String>>,
}

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    fn new(
        krate: &'ir Crate,
        module: &'ir Module,
        naming: &'ir Naming,
        index: &'ir CrateIndex<'ir>,
        diagnostics: &'ir dyn Diagnostics,
        allocator: &'a Allocator,
    ) -> Self {
        TsCodegen {
            krate,
            module,
            naming,
            index,
            diagnostics,
            failed: Cell::new(false),
            js: Js::new(allocator),
            runtime_values: RefCell::default(),
            runtime_types: RefCell::default(),
            imports: RefCell::default(),
            type_imports: RefCell::default(),
            body: Cell::new(None),
            names: RefCell::new(naming.scopes.get(&module.id).cloned().unwrap_or_default()),
            locals: RefCell::default(),
            drop_flags: RefCell::default(),
            part_flags: RefCell::default(),
            proof_dictionaries: RefCell::default(),
            projections: RefCell::default(),
            projection_names: RefCell::default(),
            callable_parameters: RefCell::default(),
            parameter_glue: RefCell::default(),
            bounds: RefCell::default(),
            loops: RefCell::default(),
            sinks: RefCell::new(vec![Vec::new()]),
            drop_glue_names: RefCell::default(),
            drop_glue_statements: RefCell::default(),
            next_drop_glue: Cell::new(0),
            temporary_frames: RefCell::default(),
            block_temporaries: RefCell::default(),
            waiting_operands: RefCell::default(),
            erase_dyn: Cell::new(false),
            dyn_record: RefCell::default(),
        }
    }

    fn error(&self, span: SpanId, message: impl Into<String>) {
        self.failed.set(true);
        self.diagnostics.error(span, message.into());
    }

    fn rejected(&self, span: SpanId, message: impl Into<String>) -> JsExpression<'a> {
        self.error(span, message);
        self.js.undefined()
    }

    fn generic_parameter(&self, id: &GenericParamId) -> String {
        naming::generic_parameter(id, self.naming.scopes.get(&self.module.id))
    }

    fn const_parameter(&self, id: &GenericParamId) -> String {
        naming::const_parameter(id, self.naming.scopes.get(&self.module.id))
    }

    /// The name this module binds a runtime export under: its own, unless an item of the module
    /// has it.
    fn runtime_local(&self, name: &'static str) -> &str {
        self.naming
            .runtime_aliases
            .get(&(self.module.id, name))
            .map_or(name, String::as_str)
    }

    /// A runtime value, imported under its name.
    fn runtime(&self, value: RuntimeValue) -> JsExpression<'a> {
        self.runtime_values.borrow_mut().insert(value);
        self.js.ident(self.runtime_local(value.as_str()))
    }

    /// `Namespace.member`.
    fn runtime_member(&self, namespace: RuntimeValue, member: &str) -> JsExpression<'a> {
        self.js.member(self.runtime(namespace), member)
    }

    /// A runtime type, imported under its name.
    fn runtime_type(&self, ty: RuntimeType) -> TSType<'a> {
        self.runtime_types.borrow_mut().insert(ty);
        self.js.ty_ref(self.runtime_local(ty.as_str()), Vec::new())
    }

    fn runtime_type_with_arguments(
        &self,
        ty: RuntimeType,
        arguments: Vec<TSType<'a>>,
    ) -> TSType<'a> {
        self.runtime_types.borrow_mut().insert(ty);
        self.js.ty_ref(self.runtime_local(ty.as_str()), arguments)
    }

    /// The expression naming an item of the crate from this module.
    fn symbol(&self, id: SymbolId, span: SpanId) -> JsExpression<'a> {
        let (Some(symbol), Some(name)) = (self.krate.symbols.get(id), self.naming.symbols.get(&id))
        else {
            return self.rejected(
                span,
                "rydshift: reference to an item that was not generated",
            );
        };
        let binding = &name.binding;
        if symbol.module == self.module.id {
            let base = self.js.ident(binding);
            return match name.member.as_deref() {
                Some(member) => self.js.member(base, member),
                None => base,
            };
        }
        let type_local = self.type_imports.borrow().get(&name.host).cloned();
        let mut imports = self.imports.borrow_mut();
        let local = imports.entry(name.host).or_insert_with(|| {
            type_local.unwrap_or_else(|| self.names.borrow_mut().fresh(binding))
        });
        let base = self.js.ident(local);
        match name.member.as_deref() {
            Some(member) => self.js.member(base, member),
            None => base,
        }
    }

    fn type_name(&self, id: SymbolId, span: SpanId) -> String {
        let (Some(symbol), Some(name)) = (self.krate.symbols.get(id), self.naming.symbols.get(&id))
        else {
            self.error(span, "rydshift: reference to a type that was not generated");
            return "never".to_string();
        };
        if symbol.module == self.module.id {
            return name.binding.clone();
        }
        if let Some(local) = self.imports.borrow().get(&name.host) {
            return local.clone();
        }
        let mut imports = self.type_imports.borrow_mut();
        imports
            .entry(name.host)
            .or_insert_with(|| self.names.borrow_mut().fresh(&name.binding))
            .clone()
    }

    /// The module's imports: the runtime's values and types, then other modules.
    fn import_statements(&self) -> Vec<Statement<'a>> {
        let js = &self.js;
        let mut statements = Vec::new();
        let values: Vec<(String, String)> = self
            .runtime_values
            .borrow()
            .iter()
            .map(|value| {
                (
                    value.as_str().to_string(),
                    self.runtime_local(value.as_str()).to_string(),
                )
            })
            .collect();
        if !values.is_empty() {
            statements.push(js.import(&values, RUNTIME_MODULE, false));
        }
        let types: Vec<(String, String)> = self
            .runtime_types
            .borrow()
            .iter()
            .filter(|ty| {
                self.runtime_values
                    .borrow()
                    .iter()
                    .all(|value| value.as_str() != ty.as_str())
            })
            .map(|ty| {
                (
                    ty.as_str().to_string(),
                    self.runtime_local(ty.as_str()).to_string(),
                )
            })
            .collect();
        if !types.is_empty() {
            statements.push(js.import(&types, RUNTIME_MODULE, true));
        }
        let mut by_module: BTreeMap<ModuleId, Vec<(String, String)>> = BTreeMap::new();
        for (id, local) in self.imports.borrow().iter() {
            if let (Some(symbol), Some(exported)) =
                (self.krate.symbols.get(*id), self.naming.symbols.get(id))
            {
                by_module
                    .entry(symbol.module)
                    .or_default()
                    .push((exported.binding.clone(), local.clone()));
            }
        }
        let value_imports = self.imports.borrow();
        let mut type_by_module: BTreeMap<ModuleId, Vec<(String, String)>> = BTreeMap::new();
        for (id, local) in self.type_imports.borrow().iter() {
            if value_imports.contains_key(id) {
                continue;
            }
            if let (Some(symbol), Some(exported)) =
                (self.krate.symbols.get(*id), self.naming.symbols.get(id))
            {
                type_by_module
                    .entry(symbol.module)
                    .or_default()
                    .push((exported.binding.clone(), local.clone()));
            }
        }
        let own_file = module_file(self.krate, self.module);
        for (module, names) in by_module {
            if let Some(source) = self.index.module(module) {
                let specifier = relative_specifier(&own_file, &module_file(self.krate, source));
                statements.push(js.import(&names, &specifier, false));
            }
        }
        for (module, names) in type_by_module {
            if let Some(source) = self.index.module(module) {
                let specifier = relative_specifier(&own_file, &module_file(self.krate, source));
                statements.push(js.import(&names, &specifier, true));
            }
        }
        statements
    }

    /// `$Process.run(main)`, which a binary's root module ends with. A `main` that returns a
    /// `Result` is run with the record that prints its error.
    fn entry_statement(&self, entry: SymbolId, failure: Option<&Proof>) -> Option<Statement<'a>> {
        let symbol = self.krate.symbols.get(entry)?;
        if symbol.module != self.module.id {
            return None;
        }
        let main = self.symbol(entry, symbol.span);
        let call = match failure {
            Some(proof) => self.js.call(
                self.runtime_member(RuntimeValue::Process, ProcessMethod::RunResult.as_str()),
                [main, self.fmt_record_for_bound(proof, symbol.span)?],
            ),
            None => self.js.call(
                self.runtime_member(RuntimeValue::Process, ProcessMethod::Run.as_str()),
                [main],
            ),
        };
        Some(self.js.expr_stmt(call))
    }
}

impl<'ir, 'a> Codegen<'ir> for TsCodegen<'ir, 'a> {
    type Output = Program<'a>;
    type ItemOutput = Vec<Statement<'a>>;
    type ExprOutput = JsExpression<'a>;
    type TypeOutput = TSType<'a>;
    type PatternOutput = JsExpression<'a>;
    type BlockOutput = Vec<Statement<'a>>;

    fn module(&self) -> &'ir Module {
        self.module
    }

    fn generate_adt(&self, adt: &'ir Adt) -> Vec<Statement<'a>> {
        self.adt_declarations(adt)
    }

    fn generate_type_alias(&self, alias: &'ir TypeAlias) -> Vec<Statement<'a>> {
        self.type_alias_declaration(alias).into_iter().collect()
    }

    fn generate_constant(&self, constant: &'ir Constant) -> Vec<Statement<'a>> {
        self.constant_declaration(constant).into_iter().collect()
    }

    fn generate_function(&self, function: &'ir Function) -> Vec<Statement<'a>> {
        self.function_declaration(function).into_iter().collect()
    }

    fn generate_trait(&self, trait_item: &'ir Trait) -> Vec<Statement<'a>> {
        trait_item
            .methods
            .iter()
            .filter_map(|method| method.default.as_ref())
            .filter_map(|function| self.generate_impl_function(function, &trait_item.generics))
            .collect()
    }

    fn generate_impl(&self, implementation: &'ir Impl) -> Vec<Statement<'a>> {
        let mut statements = Vec::new();
        if implementation.trait_ref.is_some() {
            for function in &implementation.functions {
                statements.extend(self.generate_impl_function(function, &implementation.generics));
            }
        }
        for constant in &implementation.associated_constants {
            statements.extend(self.constant_declaration(constant));
        }
        statements.extend(self.generate_impl_record(implementation));
        statements
    }

    fn generate_module(&self) -> Program<'a> {
        let mut body: Vec<Statement<'a>> = self.generate_items().into_iter().flatten().collect();
        if let CrateKind::Binary { entry, failure } = &self.krate.kind {
            body.extend(self.entry_statement(*entry, failure.as_deref()));
        }
        let mut glue = self.drop_glue_statements.take();
        glue.append(&mut body);
        body = glue;
        // Imports are known only once the body has named everything it uses.
        let mut statements = self.import_statements();
        statements.append(&mut body);
        Program::new(
            SPAN,
            SourceType::ts(),
            "",
            [],
            None,
            [],
            self.js.vec(statements),
            &self.js,
        )
    }

    fn compile_expr(&self, expression: &Expression) -> JsExpression<'a> {
        self.expression(expression)
    }

    fn compile_type(&self, ty: &Type) -> TSType<'a> {
        self.ts_type(ty)
    }

    fn compile_pattern(&self, pattern: &Pattern, value: JsExpression<'a>) -> JsExpression<'a> {
        self.pattern_condition(pattern, value)
    }

    fn compile_block(&self, block: &Block) -> Vec<Statement<'a>> {
        self.collect(|| self.block_into(block, &body::Dest::Discard, &Type::Unit))
    }

    fn compile_statement(&self, statement: &IrStatement) -> Vec<Statement<'a>> {
        self.collect(|| self.emit_ir_statement(statement))
    }
}
