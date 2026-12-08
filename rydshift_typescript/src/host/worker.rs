//! Workers: the module written for each function a worker can run, beside the place the
//! function becomes a value of the type a worker is spawned with, which registers that module
//! for the value, and spawning one, which looks the value's module up. Messages cross as the
//! bytes the island's codecs write. A place in a generic function that its type parameters choose
//! the function or the messages of is written for each instance of that function, which the place
//! picks by its key as the program runs.

use std::path::PathBuf;

use oxc_allocator::Allocator;
use oxc_ast::ast::{Expression as JsExpression, Program, Statement};
use oxc_span::{SPAN, SourceType};
use rydshift_ir::backend::{Items, OutputFile};
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::host::web::workers::{
    InstanceKey, WorkerEntry, WorkerFunction, WorkerInstances, WorkerRuns,
};
use rydshift_ir::item::Code;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::references::References;
use rydshift_ir::references::item_symbols;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::expressions::calls::SiteLayouts;
use super::super::js::Param as JsParam;
use super::super::paths::{
    module_file, registrations_file, relative_specifier, styled_address, worker_file,
};
use super::super::{CrateContext, TsCodegen};
use super::BrowserFunction;

/// What a worker runs: a function of the crate, which its module names, a closure, an instance
/// of a generic function or `mem::drop`, which its module is written of, or a closure written in
/// a generic function at one of its instances, which the module hands what a call of that
/// function at the instance hands.
#[derive(Clone)]
pub(crate) enum Runs {
    Named(SymbolId),
    Made(Box<Expression>),
    Within {
        closure: Box<Expression>,
        enclosing: Box<Call>,
    },
}

/// A function made a value of the type a worker is spawned with: what the worker runs, what its
/// messages are, where it became the value, and which instance of the function around the place
/// it is, where it is one of several.
#[derive(Clone)]
pub(crate) struct Spawned {
    runs: Runs,
    entry: WorkerEntry,
    site: SpanId,
    instance: Option<usize>,
    /// The function whose body declares the locals of a closure the worker runs.
    within: Option<SymbolId>,
}

/// What `operand`, made the function pointer `pointer`, runs in a worker, where `worker` says
/// what the place writes: one module, or one for each instance of the generic function around
/// it. An error where a function value its type parameters choose came without its instances,
/// which the driver writes for any such place.
pub(crate) fn spawned(
    operand: &Expression,
    pointer: &Type,
    worker: Option<&WorkerFunction>,
) -> Option<Result<Vec<Spawned>, ()>> {
    let site = operand.span;
    match worker? {
        WorkerFunction::Written(entry) => {
            let runs = match WorkerEntry::named(operand, pointer) {
                Some(symbol) => Runs::Named(symbol),
                None => {
                    let written = if let ExpressionKind::Function(call) = &operand.kind {
                        let mut parameters = Vec::new();
                        for argument in &call.type_arguments {
                            argument.collect_parameters(&mut parameters);
                        }
                        parameters.is_empty()
                    } else {
                        matches!(operand.kind, ExpressionKind::Closure { .. })
                    };
                    if !written {
                        return Some(Err(()));
                    }
                    Runs::Made(Box::new(operand.clone()))
                }
            };
            Some(Ok(vec![Spawned {
                runs,
                entry: entry.clone(),
                site,
                instance: None,
                within: None,
            }]))
        }
        WorkerFunction::Instances(instances) => Some(
            instances
                .instances
                .iter()
                .enumerate()
                .map(|(index, instance)| {
                    let runs = match &instance.runs {
                        WorkerRuns::Function(runs) => Runs::Made(runs.clone()),
                        WorkerRuns::Closure { enclosing } => Runs::Within {
                            closure: Box::new(operand.clone()),
                            enclosing: enclosing.clone(),
                        },
                    };
                    Ok(Spawned {
                        runs,
                        entry: instance.entry.clone(),
                        site,
                        instance: Some(index),
                        within: None,
                    })
                })
                .collect(),
        ),
    }
}

/// The functions workers of a crate run, gathered where each becomes a function value a worker
/// is spawned with.
struct WorkerEntries {
    entries: Vec<Spawned>,
    /// The function the walk is in.
    within: Option<SymbolId>,
}

/// The module of each worker a generated item of `krate` can spawn, written beside the module
/// that makes its function a value by that module's codegen.
pub(crate) fn worker_modules(context: &CrateContext<'_>) -> Vec<OutputFile> {
    let krate = context.krate;
    let mut entries = Vec::new();
    for module in &krate.modules {
        for item in &module.items {
            if context.items.includes(item.symbol()) || matches!(context.items, Items::All) {
                let mut found = WorkerEntries {
                    entries: Vec::new(),
                    within: None,
                };
                item_symbols(item, &mut found);
                entries.extend(found.entries.into_iter().map(|entry| (module, entry)));
            }
        }
    }
    // Every module of every crate that registers something a message can name.
    let registering = vec![registrations_file(context.krate)];
    let mut written: Vec<PathBuf> = Vec::new();
    let mut files = Vec::new();
    for (module, spawned) in &entries {
        let allocator = Allocator::default();
        let codegen = TsCodegen::new(context, module, &allocator);
        let Some((path, program)) = codegen.worker_module(spawned, &registering) else {
            continue;
        };
        // A function a module makes a value of more than once has one module.
        if codegen.failed.get() || written.contains(&path) {
            continue;
        }
        written.push(path.clone());
        files.push(OutputFile {
            path,
            code: oxc_codegen::Codegen::new().build(&program).code,
        });
    }
    files
}

impl References for WorkerEntries {
    fn symbol(&mut self, _symbol: SymbolId) {}

    fn reified(&mut self, operand: &Expression, pointer: &Type, worker: Option<&WorkerFunction>) {
        if let Some(Ok(spawned)) = spawned(operand, pointer, worker) {
            self.entries
                .extend(spawned.into_iter().map(|spawned| Spawned {
                    within: self.within,
                    ..spawned
                }));
        }
    }

    fn function(&mut self, symbol: SymbolId) {
        self.within = Some(symbol);
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `Browser.spawnWorker(value, sent, answered)`: the worker of the module `value` was
    /// registered with where it became a function value.
    pub(super) fn spawn_worker(
        &self,
        entry: &WorkerEntry,
        value: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.js.call(
            self.browser(BrowserFunction::SpawnWorker),
            [
                value,
                self.message_wire(&entry.sent, &entry.proofs, span),
                self.message_wire(&entry.answered, &entry.proofs, span),
            ],
        )
    }

    /// `value`, a function made a value of the type a worker is spawned with, registered with
    /// the module written for it: `Browser.workerEntry(value, () => new Worker(new URL(
    /// "./m.worker.f.ts", import.meta.url), { type: "module" }))`, written so that a bundler
    /// finds the worker's module by it. A place written for each instance of the function
    /// around it registers a value of its own with the module of the instance it is.
    pub(crate) fn worker_entry(
        &self,
        spawned: &[Spawned],
        worker: &WorkerFunction,
        (value, pointer): (JsExpression<'a>, &Type),
        site: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let mut makers = Vec::new();
        for one in spawned {
            let Some(file) = self.worker_file_of(one) else {
                return self.rejected(site, "rydshift: a worker's function has no output name");
            };
            let specifier = styled_address(
                relative_specifier(&module_file(self.krate, self.module), &file),
                self.program.imports,
            );
            let url = js.construct(
                js.ident("URL"),
                [js.string(&specifier), js.import_meta_url()],
            );
            let options = js.object([("type".to_string(), js.string("module"))]);
            makers
                .push(js.arrow_expr(Vec::new(), js.construct(js.ident("Worker"), [url, options])));
        }
        match worker {
            WorkerFunction::Written(_) => match makers.into_iter().next() {
                Some(maker) => js.call(self.browser(BrowserFunction::WorkerEntry), [value, maker]),
                None => self.rejected(site, "rydshift: a worker's function has no module"),
            },
            WorkerFunction::Instances(instances) => {
                // A generic function is one value whatever its instance, so each place's value
                // is a function of its own that calls it.
                let scope = self.names.borrow_mut().fresh("scope");
                let Type::Function { params, .. } = pointer else {
                    return self.rejected(
                        site,
                        "rydshift: a worker's function value of no function type",
                    );
                };
                let own = js.arrow_expr(
                    vec![JsParam {
                        name: scope.clone(),
                        ty: params.first().map(|scope| self.compile_type(scope)),
                        optional: false,
                    }],
                    js.call(value, [js.ident(&scope)]),
                );
                let choices = instances
                    .instances
                    .iter()
                    .zip(makers)
                    .map(|(instance, maker)| {
                        js.array([self.instance_key(&instance.key, site), maker])
                    });
                js.call(
                    self.browser(BrowserFunction::ChosenWorkerEntry),
                    [own, self.place_key(instances, site), js.array(choices)],
                )
            }
        }
    }

    /// `Browser.instanceKey([identities], [consts])` of the instance the place is running in:
    /// the identities of the layouts it is handed of its type parameters, and its const
    /// parameters' values.
    fn place_key(&self, instances: &WorkerInstances, span: SpanId) -> JsExpression<'a> {
        self.instance_place_key(instances.keyed_by, &instances.consts, span)
    }

    /// `Browser.instanceKey([identities], [consts])` of the instance a place is running in,
    /// keyed by the layouts `keyed_by` hands and the const parameters `consts`.
    pub(crate) fn instance_place_key(
        &self,
        keyed_by: LayoutSite,
        consts: &[GenericParamId],
        span: SpanId,
    ) -> JsExpression<'a> {
        let identities = self
            .site_layouts(Some(keyed_by), span)
            .into_iter()
            .map(|layout| self.layout_identity(layout));
        let consts = consts
            .iter()
            .map(|parameter| self.js.ident(&self.const_parameter(parameter)));
        self.js.call(
            self.browser(BrowserFunction::InstanceKey),
            [self.js.array(identities), self.js.array(consts)],
        )
    }

    /// `Browser.instanceKey([identities], [consts])` of the instance `key` names.
    pub(crate) fn instance_key(&self, key: &InstanceKey, span: SpanId) -> JsExpression<'a> {
        let identities = key
            .types
            .iter()
            .map(|identity| self.js.string(&identity.to_string()));
        let consts = key
            .consts
            .iter()
            .map(|constant| self.const_argument(constant, span));
        self.js.call(
            self.browser(BrowserFunction::InstanceKey),
            [self.js.array(identities), self.js.array(consts)],
        )
    }

    fn worker_file_of(&self, spawned: &Spawned) -> Option<PathBuf> {
        let name = match &spawned.runs {
            Runs::Named(symbol) => self.naming.symbols.get(symbol)?.binding.clone(),
            // Of the place it became a value, which no other worker function is.
            Runs::Made(_) | Runs::Within { .. } => format!("made{}", spawned.site.index),
        };
        let name = match spawned.instance {
            Some(index) => format!("{name}.{index}"),
            None => name,
        };
        Some(worker_file(self.krate, self.module, &name))
    }

    /// What the worker runs at a closure written in a generic function: the function's own
    /// parameters bound as its declaration binds them, around the closure, handed what a call
    /// of the function at the instance hands it, and nothing for its values, which a worker's
    /// closure captures none of.
    fn closure_within(&self, closure: &Expression, enclosing: &Call) -> Option<JsExpression<'a>> {
        let CallItem::Function(symbol) = &enclosing.item else {
            return None;
        };
        let declaration = self.index.function(*symbol)?;
        let Code::Body { params, .. } = &declaration.function.code else {
            return None;
        };
        let around =
            self.function_returning(declaration.function, declaration.parent_generics, closure);
        let mut arguments: Vec<JsExpression<'a>> =
            params.iter().map(|_| self.js.undefined()).collect();
        arguments.extend(self.generic_arguments_at(
            enclosing,
            *symbol,
            closure.span,
            SiteLayouts::Own,
        ));
        Some(self.js.call(self.js.function_expr(around), arguments))
    }

    /// The module a worker loads, generated by the codegen of the module that makes its function
    /// a value: `Browser.serveWorker(run, sent, answered)`, `run` imported from beside it, or
    /// written in it.
    pub(crate) fn worker_module(
        &self,
        spawned: &Spawned,
        registering: &[PathBuf],
    ) -> Option<(PathBuf, Program<'a>)> {
        let js = &self.js;
        let file = self.worker_file_of(spawned)?;
        let span = spawned.site;
        // Beside the module, what the module declares is imported from it.
        self.beside.set(true);
        let mut run = None;
        let made = self.collect(|| {
            run = match &spawned.runs {
                Runs::Named(symbol) => Some(self.symbol(*symbol, span)),
                Runs::Made(operand) => {
                    // A closure's locals are those its function's body declares.
                    if let Some(body) = spawned
                        .within
                        .and_then(|within| self.index.function(within))
                        .and_then(|declaration| match &declaration.function.code {
                            Code::Body { body, .. } => Some(body.as_ref()),
                            Code::Island(_) | Code::Declared { .. } => None,
                        })
                    {
                        self.start_body(body);
                    }
                    Some(self.compile_expr(operand))
                }
                Runs::Within { closure, enclosing } => self.closure_within(closure, enclosing),
            };
        });
        let run = run?;
        let serve = js.call(
            self.browser(BrowserFunction::ServeWorker),
            [
                run,
                self.message_wire(&spawned.entry.sent, &spawned.entry.proofs, span),
                self.message_wire(&spawned.entry.answered, &spawned.entry.proofs, span),
            ],
        );
        // Imports are known only once what the module runs has named everything it uses.
        let mut statements: Vec<Statement<'a>> = vec![self.held_import()];
        statements.extend(self.import_statements());
        // Every function a message can name is registered on this side too.
        statements.extend(registering.iter().map(|registered| {
            js.import_for_effect(&styled_address(
                relative_specifier(&file, registered),
                self.program.imports,
            ))
        }));
        statements.extend(self.gathered_declarations());
        statements.extend(made);
        statements.push(js.expr_stmt(serve));
        Some((
            file,
            Program::new(
                SPAN,
                SourceType::ts(),
                "",
                [],
                None,
                [],
                js.vec(statements),
                js,
            ),
        ))
    }
}
