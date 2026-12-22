//! An island function as generated code has it: a function that hands its arguments to an
//! export of the crate's island and reads the answer. The island is loaded by a module of
//! its own, which every module with such a function imports it from.

mod carried;
pub(crate) mod check;
mod codec_parameters;
mod instances;
mod lent;
mod objects;
mod placed;
mod proxied;
mod standard_wire;
mod stepped_items;
mod stepped_parts;
mod stepped_sources;
mod tracked;
mod value_wire;
pub(crate) mod wasm;
pub(crate) mod wire;

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::backend::OutputFile;
use rydshift_ir::island::home::{Convention, Island, IslandExport, IslandHome, LentText, Scalar};
use rydshift_ir::island::manifest::{Unit, crate_key};
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;
use rydshift_ir::{Crate, CrateKind};

use super::TsCodegen;
use super::decisions::TsProgram;
use super::js::{Function as JsFunction, Param as JsParam};
use super::names::value_case;
use super::paths::{island_file_name, island_loader_file, relative_specifier};
use super::runtime::island::{ISLAND_BINDING, IslandMember};
use super::runtime::island_codecs::CodecMethod;
use super::runtime::types::RuntimeType;
use super::runtime::{RUNTIME_MODULE, RuntimeValue};
use lent::Lent;
use proxied::{CallProxies, SLOT_MOVING, SLOT_READING};
use wire::untyped;

/// Whether the crate's generated code has an island to load.
pub(super) fn has_island(krate: &Crate) -> bool {
    !matches!(krate.island, IslandHome::None)
}

/// The module that loads the crate's island and exports it. The island is a file beside the
/// module, and is there before anything that imports the module runs. A binary's island is
/// the program's, and holds the island functions of its library and its dependencies too: the
/// binary claims it, and every other crate's module loads that in place of its own. A
/// dependency has no island of its own: its island functions are the program's, and so are those
/// of a published translation, whose own island only a program with none loads.
pub(super) fn island_loader(krate: &Crate, program: &TsProgram) -> OutputFile {
    let namespace = RuntimeValue::Island.as_str();
    let (unit, load) = match krate.kind {
        CrateKind::Library => (Unit::Library, IslandMember::Load),
        CrateKind::Binary { .. } => (Unit::Binary, IslandMember::Claim),
    };
    let loader = island_loader_file(krate);
    let file = match &krate.island {
        IslandHome::Program(file) => relative_specifier(&loader, file),
        IslandHome::None | IslandHome::Own => format!("./{}", island_file_name(krate)),
    };
    OutputFile {
        path: loader,
        code: format!(
            "import {{ {namespace} }} from \"{runtime}\";\n\nexport const {ISLAND_BINDING} = await {namespace}.{load}(new URL(\"{file}\", import.meta.url), \"{key}\"{holds});\n",
            runtime = program.runtime.as_deref().unwrap_or(RUNTIME_MODULE),
            load = load.as_str(),
            key = crate_key(unit, &krate.origin.identity(&krate.name)),
            holds = held_islands(krate),
        ),
    }
}

/// The keys of the published translations the crate links whose island functions its own island
/// holds, which the runtime hands those packages in place of theirs: nothing for a binary, whose
/// island every package of the program takes.
fn held_islands(krate: &Crate) -> String {
    if matches!(krate.kind, CrateKind::Binary { .. }) {
        return String::new();
    }
    let keys: Vec<String> = krate
        .linked
        .iter()
        .filter(|linked| linked.holds_published_island())
        .map(|linked| {
            format!(
                "\"{}\"",
                crate_key(Unit::Library, &linked.origin.identity(&linked.name))
            )
        })
        .collect();
    if keys.is_empty() {
        String::new()
    } else {
        format!(", [{}]", keys.join(", "))
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The crate's island, under the name this module imports it by.
    pub(super) fn island_instance(&self) -> JsExpression<'a> {
        self.codec_scoped.set(true);
        let mut local = self.island_local.borrow_mut();
        let name = local.get_or_insert_with(|| self.names.borrow_mut().fresh(ISLAND_BINDING));
        self.js.ident(name)
    }

    /// The island that keeps the values of `adt`, a type an island keeps: its crate's, under the
    /// name this module imports it by.
    pub(super) fn island_of(&self, adt: SymbolId) -> JsExpression<'a> {
        if adt.krate == self.krate.key {
            return self.island_instance();
        }
        let mut linked = self.linked_islands.borrow_mut();
        let name = linked
            .entry(adt.krate)
            .or_insert_with(|| self.names.borrow_mut().fresh(ISLAND_BINDING));
        self.js.ident(name)
    }

    /// What stands for a function with no place in the source, which is reported: the build that
    /// generated it fails.
    fn unplaced_binding(&self) -> JsFunction<'a> {
        JsFunction {
            type_params: Vec::new(),
            params: Vec::new(),
            return_type: self.js.ty_never(),
            body: Vec::new(),
        }
    }

    /// The function generated for one that is reached through an export of the island.
    pub(super) fn island_binding(
        &self,
        function: &Function,
        island: &Island,
        export: &IslandExport,
    ) -> JsFunction<'a> {
        let Some(span) = self.symbol_span(function.symbol) else {
            return self.unplaced_binding();
        };
        let mut params = Vec::new();
        let mut body = Vec::new();
        for param in &island.params {
            let name = self.names.borrow_mut().fresh(&value_case(&param.name));
            params.push(JsParam {
                name,
                ty: Some(self.compile_type(&param.ty)),
                optional: false,
            });
        }
        let arguments = island
            .params
            .iter()
            .zip(&params)
            .map(|(param, bound)| (&param.ty, bound.name.as_str()));
        self.whole_call(export, &function.output, arguments, span, &mut body);
        JsFunction {
            type_params: Vec::new(),
            params,
            return_type: self.compile_type(&function.output),
            body,
        }
    }

    /// A call of `export`, which takes and gives each value as it is and gives an `output`.
    pub(in crate::island) fn whole_call<'call>(
        &self,
        export: &IslandExport,
        output: &Type,
        arguments: impl Iterator<Item = (&'call Type, &'call str)>,
        span: SpanId,
        body: &mut Vec<Statement<'a>>,
    ) {
        match export.convention {
            Convention::Direct => self.direct_call(&export.name, output, arguments, span, body),
            Convention::Bytes => {
                self.bytes_call(export, output, arguments, span, body, None);
            }
        }
    }

    /// A call whose values each cross as themselves: the export takes each through its
    /// codec, and what it gives back is read through the codec of the function's type.
    fn direct_call<'call>(
        &self,
        export: &str,
        output: &Type,
        arguments: impl Iterator<Item = (&'call Type, &'call str)>,
        span: SpanId,
        body: &mut Vec<Statement<'a>>,
    ) {
        let direct = |ty: &Type| {
            match Scalar::of(ty) {
            Some(scalar) => self.scalar_wire(scalar),
            None => self.rejected(
                span,
                "rydshift: a value that is not one value of the machine was selected to cross to an island as one",
            ),
        }
        };
        let mut lowered = vec![self.island_instance(), self.js.string(export)];
        lowered.extend(arguments.map(|(ty, name)| {
            self.codec_call(direct(ty), CodecMethod::Lower, [self.js.ident(name)])
        }));
        let called = self.js.call(
            self.runtime_member(RuntimeValue::Island, IslandMember::Call.as_str()),
            lowered,
        );
        body.push(match output {
            Type::Unit => self.js.expr_stmt(called),
            output => self.js.ret(Some(self.codec_call(
                direct(output),
                CodecMethod::Lift,
                [called],
            ))),
        });
    }

    /// A call whose values cross as bytes: each argument is written with the codec of its
    /// type, and the answer is read with the codec of the function's. What a parameter that
    /// is a mutable reference borrows is written like any other value, and read back into
    /// the place it was borrowed from before the answer is, or, where the values the call gives
    /// borrow it, among the news of the island's cells once the last of them is gone.
    fn bytes_call<'call>(
        &self,
        export: &IslandExport,
        output: &Type,
        arguments: impl Iterator<Item = (&'call Type, &'call str)>,
        span: SpanId,
        body: &mut Vec<Statement<'a>>,
        proxies: Option<&CallProxies<'_>>,
    ) {
        let member =
            |member: IslandMember| self.runtime_member(RuntimeValue::Island, member.as_str());
        let call = self.names.borrow_mut().fresh("call");
        let answer = self.names.borrow_mut().fresh("answer");
        let changed = self.names.borrow_mut().fresh("changed");
        // What is lent to a function that reads addresses crosses with where it lies: a run in the
        // array that holds it, and text where the crate, which reads its addresses so, has it.
        let arguments: Vec<(&Type, &str)> = arguments.collect();
        // The crate keeps where the elements of each slice it lends so lie.
        if export.lent_text == LentText::Placed {
            let mut slices = Vec::new();
            for (ty, _) in &arguments {
                ty.lent_slices(&mut slices);
            }
            for slice in &slices {
                self.address_read(slice);
                // The crate is generated again with each part of such a slice a view of it.
                if !self.addressed.own().holds(slice) {
                    self.unplaced(slice, span);
                }
            }
        }
        let begun = match export.lent_text {
            LentText::GivenBack | LentText::Placed => self
                .js
                .call(member(IslandMember::BeginPlacing), [self.island_instance()]),
            LentText::Copied => self.js.call(member(IslandMember::Begin), []),
        };
        body.push(self.js.let_decl(&call, None, Some(begun), true));
        // The entries of the parameters' implementations come first.
        if let Some(proxies) = proxies {
            body.push(self.js.expr_stmt(self.js.call(
                member(IslandMember::ProxyTypes),
                [self.js.ident(&proxies.proxies), self.js.ident(&call)],
            )));
        }
        let mut written_back = Vec::new();
        // An answer that refers into what was lent to change is found among the places of each
        // parameter, and the codecs they are written with find the parts of what they write.
        let placing = self.lends_to_change(output);
        let outer_placing = self.placing.replace(placing);
        let mut lent_places = Vec::new();
        // Each argument is written in the order the export reads them.
        let mut chunks = Vec::new();
        for ((ty, name), position) in arguments.into_iter().zip(0_u32..) {
            let mut chunk = Vec::new();
            if let Some((handed, holder)) = proxies.and_then(|proxies| proxies.argument(ty)) {
                if placing {
                    lent_places.push(None);
                }
                chunk.push(self.js.expr_stmt(self.js.call(
                    member(handed),
                    [
                        self.js.ident(holder),
                        self.js.ident(&call),
                        self.js.ident(name),
                    ],
                )));
                chunks.push(Some(chunk));
                continue;
            }
            let lent = match ty {
                // A formatter crosses as how it formats, and what the island wrote to the one
                // it lent is written to it after the call, however the call ends.
                Type::Reference {
                    mutable: true,
                    pointee,
                } if matches!(**pointee, Type::Std(StdType::Formatter, _)) => Lent {
                    codec: self
                        .runtime_member(RuntimeValue::Island, IslandMember::Formatter.as_str()),
                    value: self.js.ident(name),
                    back: Some(self.js.expr_stmt(self.js.call(
                        self.runtime_member(RuntimeValue::Island, IslandMember::Formatted.as_str()),
                        [
                            self.js.ident(name),
                            self.codec_call(
                                self.runtime_member(
                                    RuntimeValue::Island,
                                    IslandMember::Text.as_str(),
                                ),
                                CodecMethod::Decode,
                                [self.js.ident(&changed)],
                            ),
                        ],
                    ))),
                },
                // A value that stays in the island is changed where it is: its handle is all
                // that crosses.
                Type::Reference {
                    mutable: true,
                    pointee,
                } if self.stays_in_island(pointee) => Lent {
                    codec: self.wire(pointee, span),
                    value: self.js.ident(name),
                    back: None,
                },
                Type::Reference {
                    mutable: true,
                    pointee,
                } => self.lent_to_change(pointee, name, &changed, span, proxies),
                // A value of a slot inside what is lent is lent with it; inside what is moved,
                // it is the island's.
                Type::Reference { mutable: false, .. } => Lent {
                    codec: self.call_wire(proxies, SLOT_READING, ty, span),
                    value: self.js.ident(name),
                    back: None,
                },
                _ => Lent {
                    codec: self.call_wire(proxies, SLOT_MOVING, ty, span),
                    value: self.js.ident(name),
                    back: None,
                },
            };
            let back = match lent.back {
                // Named first, its changes read back when they go home.
                Some(back) if export.goes_home.contains(&position) => {
                    chunk.push(self.js.expr_stmt(self.js.call(
                        member(IslandMember::GoesHome),
                        [
                            self.island_instance(),
                            self.js.ident(&call),
                            self.js.arrow(vec![untyped(&changed)], None, vec![back]),
                        ],
                    )));
                    None
                }
                back => back,
            };
            chunk.push(self.js.expr_stmt(self.codec_call(
                lent.codec,
                CodecMethod::Encode,
                [self.js.ident(&call), lent.value],
            )));
            if placing {
                lent_places.push(Some(self.kept_places(&call, ty, name, span, &mut chunk)));
            }
            let nested = match ty {
                Type::Reference { mutable: true, .. } => false,
                _ => self.lends_to_change(ty),
            };
            if nested {
                let places = self.names.borrow_mut().fresh("places");
                chunk.push(
                    self.js.let_decl(
                        &places,
                        None,
                        Some(
                            self.js
                                .call(member(IslandMember::Changes), [self.js.ident(&call)]),
                        ),
                        true,
                    ),
                );
                written_back.push(self.js.expr_stmt(self.js.call(
                    member(IslandMember::Changed),
                    [self.js.ident(&places), self.js.ident(&changed)],
                )));
            }
            written_back.extend(back);
            chunks.push(Some(chunk));
        }
        for position in export.order.positions(chunks.len()) {
            if let Some(chunk) = chunks.get_mut(position).and_then(Option::take) {
                body.extend(chunk);
            }
        }
        self.placing.set(outer_placing);
        let answer_lent = placing.then(|| {
            let lent = self.names.borrow_mut().fresh("lent");
            let places = lent_places.into_iter().map(|places| match places {
                Some(places) => self.js.ident(&places),
                None => self.js.array([]),
            });
            // The places of each parameter, none where it lends nothing to change.
            let placed = self
                .js
                .ty_array(self.js.ty_array(self.runtime_type(RuntimeType::IslandLent)));
            body.push(
                self.js
                    .let_decl(&lent, Some(placed), Some(self.js.array(places)), true),
            );
            lent
        });
        let mut sent = vec![
            self.island_instance(),
            self.js.string(&export.name),
            self.js.ident(&call),
        ];
        let send = if written_back.is_empty() {
            IslandMember::Send
        } else {
            sent.push(self.js.arrow(vec![untyped(&changed)], None, written_back));
            IslandMember::SendChanging
        };
        body.push(
            self.js
                .let_decl(&answer, None, Some(self.js.call(member(send), sent)), true),
        );
        let finished = |answer: &str| {
            self.js.expr_stmt(
                self.js
                    .call(member(IslandMember::Finish), [self.js.ident(answer)]),
            )
        };
        if *output == Type::Unit {
            body.push(finished(&answer));
            return;
        }
        let value = self.names.borrow_mut().fresh("value");
        let outer_lent = self.answer_lent.replace(answer_lent);
        let read = match proxies.and_then(|proxies| proxies.holder(output)) {
            // A value of the program's the function gives back is the one it holds by the entry.
            Some(holder) => self.js.call(
                member(IslandMember::ProxyMoved),
                [self.js.ident(holder), self.js.ident(&answer)],
            ),
            None => self.codec_call(
                self.call_wire(proxies, SLOT_MOVING, output, span),
                CodecMethod::Decode,
                [self.js.ident(&answer)],
            ),
        };
        self.answer_lent.replace(outer_lent);
        // Nothing is after what never returns.
        if *output == Type::Never {
            body.push(self.js.ret(Some(read)));
            return;
        }
        body.push(self.js.let_decl(&value, None, Some(read), true));
        body.push(finished(&answer));
        body.push(self.js.ret(Some(self.js.ident(&value))));
    }

    /// Whether a value of `ty` may hold an allocation shared with an island.
    pub(super) fn holds_shared(&self, ty: &Type) -> bool {
        rydshift_ir::island::shared::holds_shared(ty, &|symbol| {
            self.index.adt(symbol).and_then(|adt| adt.fields())
        })
    }

    /// Whether a value of `ty` may hold a mutable reference, whose place takes what the island
    /// leaves there.
    fn lends_to_change(&self, ty: &Type) -> bool {
        rydshift_ir::island::shared::holds_mutable_reference(ty, &|symbol| {
            self.index.adt(symbol).and_then(|adt| adt.fields())
        })
    }

    /// Whether a value of type `ty` stays in the island, generated code holding a handle.
    pub(crate) fn stays_in_island(&self, ty: &Type) -> bool {
        match ty {
            Type::Adt(symbol, _, _) => self
                .index
                .adt(*symbol)
                .is_some_and(|adt| adt.fields().is_none()),
            // A slice of values that stay in the island is where they are.
            Type::Slice(element) => self.stays_in_island(element),
            _ => false,
        }
    }
}
