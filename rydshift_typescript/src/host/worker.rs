//! Workers: the module written for each function a worker can run, beside the place the
//! function becomes a value of the type a worker is spawned with, which registers that module
//! for the value, and spawning one, which looks the value's module up. Messages cross as the
//! bytes the island's codecs write.

use std::path::PathBuf;

use oxc_allocator::Allocator;
use oxc_ast::ast::{Expression as JsExpression, Program, Statement};
use oxc_span::{SPAN, SourceType};
use rydshift_ir::backend::{Items, OutputFile};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::host::web::WorkerEntry;
use rydshift_ir::item::Code;
use rydshift_ir::references::References;
use rydshift_ir::references::item_symbols;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::paths::{module_file, relative_specifier, styled_address, worker_file};
use super::super::{CrateContext, TsCodegen};
use super::BrowserFunction;

/// What a worker runs: a function of the crate's, which its module names, or a closure, an
/// instance of a generic function or `mem::drop`, which its module is written of.
#[derive(Clone)]
pub(crate) enum Runs {
    Named(SymbolId),
    Made(Box<Expression>),
}

/// A function made a value of the type a worker is spawned with: what the worker runs, the
/// types of its messages, and where it became the value.
#[derive(Clone)]
pub(crate) struct Spawned {
    runs: Runs,
    sent: Type,
    answered: Type,
    site: SpanId,
    /// The function whose body declares the locals of a closure the worker runs.
    within: Option<SymbolId>,
}

/// What `operand`, made the function pointer `pointer`, runs in a worker, where `pointer` is
/// the type a worker is spawned with: a function or a closure written where it becomes the
/// value. An error where it is an instance chosen by the type parameters around it, which no
/// module can be written of before the program runs.
pub(crate) fn spawned(operand: &Expression, pointer: &Type) -> Option<Result<Spawned, ()>> {
    let [sent, answered] = WorkerEntry::messages(pointer)? else {
        return None;
    };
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
    Some(Ok(Spawned {
        runs,
        sent: sent.clone(),
        answered: answered.clone(),
        site: operand.span,
        within: None,
    }))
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
    let mut written: Vec<PathBuf> = Vec::new();
    let mut files = Vec::new();
    for (module, spawned) in &entries {
        let allocator = Allocator::default();
        let codegen = TsCodegen::new(context, module, &allocator);
        let Some((path, program)) = codegen.worker_module(spawned) else {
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

    fn reified(&mut self, operand: &Expression, pointer: &Type) {
        if let Some(Ok(spawned)) = spawned(operand, pointer) {
            self.entries.push(Spawned {
                within: self.within,
                ..spawned
            });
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
                self.wire(&entry.sent, span),
                self.wire(&entry.answered, span),
            ],
        )
    }

    /// `value`, a function made a value of the type a worker is spawned with, registered with
    /// the module written for it: `Browser.workerEntry(value, () => new Worker(new URL(
    /// "./m.worker.f.ts", import.meta.url), { type: "module" }))`, written so that a bundler
    /// finds the worker's module by it.
    pub(crate) fn worker_entry(
        &self,
        spawned: &Spawned,
        value: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Some(file) = self.worker_file_of(spawned) else {
            return self.rejected(
                spawned.site,
                "rydshift: a worker's function has no output name",
            );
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
        let worker = js.construct(js.ident("Worker"), [url, options]);
        js.call(
            self.browser(BrowserFunction::WorkerEntry),
            [value, js.arrow_expr(Vec::new(), worker)],
        )
    }

    fn worker_file_of(&self, spawned: &Spawned) -> Option<PathBuf> {
        let name = match &spawned.runs {
            Runs::Named(symbol) => self.naming.symbols.get(symbol)?.binding.clone(),
            // Of the place it became a value, which no other worker function is.
            Runs::Made(_) => format!("made{}", spawned.site.index),
        };
        Some(worker_file(self.krate, self.module, &name))
    }

    /// The module a worker loads, generated by the codegen of the module that makes its function
    /// a value: `Browser.serveWorker(run, sent, answered)`, `run` imported from beside it, or
    /// written in it.
    pub(crate) fn worker_module(&self, spawned: &Spawned) -> Option<(PathBuf, Program<'a>)> {
        let js = &self.js;
        let file = self.worker_file_of(spawned)?;
        let span = spawned.site;
        // Beside the module, what the module declares is imported from it.
        self.beside.set(true);
        let mut run = None;
        let made = self.collect(|| {
            run = Some(match &spawned.runs {
                Runs::Named(symbol) => self.symbol(*symbol, span),
                Runs::Made(operand) => {
                    // A closure's locals are those its function's body declares.
                    if let Some(body) = spawned
                        .within
                        .and_then(|within| self.index.function(within))
                        .and_then(|declaration| match &declaration.function.code {
                            Code::Body { body, .. } => Some(body.as_ref()),
                            Code::Island(_) => None,
                        })
                    {
                        self.start_body(body);
                    }
                    self.compile_expr(operand)
                }
            });
        });
        let run = run?;
        let serve = js.call(
            self.browser(BrowserFunction::ServeWorker),
            [
                run,
                self.wire(&spawned.sent, span),
                self.wire(&spawned.answered, span),
            ],
        );
        // Imports are known only once what the module runs has named everything it uses.
        let mut statements: Vec<Statement<'a>> = self.import_statements();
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
