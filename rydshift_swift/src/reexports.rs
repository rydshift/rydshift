//! What a module re-exports, in its namespace: a `typealias` of a type, a trait or a whole
//! module, a property that reads a constant where it is, and a function that calls the one it
//! stands for, which Swift gives no other name.

use rustc_hash::{FxHashMap, FxHashSet};
use rydshift_ir::Crate;
use rydshift_ir::body::Body;
use rydshift_ir::item::{Constant, ConstantKind, ConstantRead, Function, Item};
use rydshift_ir::reexport::{Reexport, Reexports};
use rydshift_ir::symbol::{ModuleId, SymbolId};

use crate::SwiftCodegen;
use crate::body::addressed_references::signatures::Slot;
use crate::items::Member;
use crate::items::inout::member_place;
use crate::items::shims::forwarded;
use crate::items::signature::Signature;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};

/// The name each module of `krate` gives each item it re-exports, in their order. A name an item
/// or a module of the same namespace has is the item's, as Rust names a type and a value apart
/// and Swift does not. `item_name` is the Swift name of an item.
pub(crate) fn reexport_names(
    krate: &Crate,
    item_name: impl Fn(SymbolId) -> Option<String>,
) -> FxHashMap<ModuleId, Vec<String>> {
    let mut inner: FxHashMap<&[String], Vec<&str>> = FxHashMap::default();
    for (last, parent) in krate
        .modules
        .iter()
        .filter_map(|module| module.path.split_last())
    {
        inner.entry(parent).or_default().push(last);
    }
    krate
        .modules
        .iter()
        .filter(|module| !module.reexports.items().is_empty())
        .map(|module| {
            let mut taken: FxHashSet<String> = module
                .items
                .iter()
                .filter_map(|item| item_name(item.symbol()))
                .chain(
                    inner
                        .get(module.path.as_slice())
                        .into_iter()
                        .flatten()
                        .map(|name| (*name).to_owned()),
                )
                .collect();
            let names = module
                .reexports
                .items()
                .iter()
                .map(|reexport| {
                    let mut name = reexport.name.clone();
                    let mut number = 2_u32;
                    while !taken.insert(name.clone()) {
                        name = format!("{}{number}", reexport.name);
                        number = number.saturating_add(1);
                    }
                    name
                })
                .collect();
            (module.id, names)
        })
        .collect()
}

/// Every name the modules of `krate` declare, which code in them reads before a Swift module's.
pub(crate) fn declared_names(krate: &Crate) -> FxHashSet<String> {
    krate
        .modules
        .iter()
        .flat_map(|module| {
            module
                .path
                .last()
                .cloned()
                .into_iter()
                .chain(
                    module
                        .items
                        .iter()
                        .filter_map(|item| Some(krate.symbols.get(item.symbol())?.name.clone())),
                )
                .chain(
                    module
                        .reexports
                        .items()
                        .iter()
                        .map(|reexport| reexport.name.clone()),
                )
        })
        .collect()
}

/// Whether the module at `path` is within one that is another path of a module, which Swift
/// reaches it through.
pub(crate) fn is_within_another_path(krate: &Crate, path: &[String]) -> bool {
    krate.modules.iter().any(|module| {
        matches!(module.reexports, Reexports::Whole(_))
            && module.path.len() < path.len()
            && path.starts_with(&module.path)
    })
}

/// `name`, another name of what `path` names.
fn alias(name: String, path: Vec<String>) -> Declaration {
    Declaration::TypeAlias {
        name,
        ty: SwiftType::Named {
            path,
            arguments: Vec::new(),
        },
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// The module that is another path of `whole`, under its last name in its parent's namespace.
    pub(crate) fn other_path(&self, whole: ModuleId, name: String) -> Option<Declaration> {
        let Some(path) = self.context.index.module_namespace(whole) else {
            self.error_unplaced("rydshift: a module re-exported that the crate does not hold");
            return None;
        };
        Some(alias(name, path))
    }

    /// What the module re-exports, each a member of its namespace.
    pub(crate) fn reexport_declarations(&self) -> Vec<Declaration> {
        let names = self.context.index.reexport_names(self.module.id);
        self.module
            .reexports
            .items()
            .iter()
            .zip(names)
            .filter_map(|(reexport, name)| self.reexported(reexport, name.clone()))
            .collect()
    }

    /// `reexport` under `name`: none for a type alias, which every type written stands for.
    fn reexported(&self, reexport: &Reexport, name: String) -> Option<Declaration> {
        let index = self.context.index;
        let (Some(item), Some(path)) = (
            index.item(self.context.krate, reexport.item),
            index.path(self.context.krate, reexport.item),
        ) else {
            self.error(
                reexport.span,
                "rydshift: an item re-exported that no crate of the program holds",
            );
            return None;
        };
        match item {
            Item::Adt(_) | Item::Trait(_) => Some(alias(name, path)),
            Item::Constant(constant) => self.reexported_constant(constant, name, &path),
            Item::Function(function) => {
                let declared = self.member_scoped(function, Member::Module, || {
                    self.reexported_function(function, name, &path, reexport)
                });
                declared.map(|declared| self.isolated(function.symbol, declared))
            }
            Item::TypeAlias(_) | Item::Impl(_) => None,
        }
    }

    fn reexported_constant(
        &self,
        constant: &'ir Constant,
        name: String,
        path: &[String],
    ) -> Option<Declaration> {
        let ty = self.swift_type(&constant.ty, self.symbol_span(constant.symbol))?;
        let read = Expression::qualified(path)?;
        let written = match constant.kind {
            ConstantKind::Const(ConstantRead::Fresh) => {
                return Some(self.isolated(
                    constant.symbol,
                    Declaration::Function(SwiftFunction {
                        name,
                        is_static: true,
                        generics: Vec::new(),
                        params: Vec::new(),
                        throws: Some(panics()),
                        output: ty,
                        requirements: Vec::new(),
                        body: Some(vec![Statement::Return(Some(read.call(Vec::new()).tried()))]),
                    }),
                ));
            }
            ConstantKind::Static { mutable: true, .. } => Some(vec![Statement::Assign {
                target: read.clone(),
                value: Expression::name("newValue"),
            }]),
            ConstantKind::Const(ConstantRead::Shared | ConstantRead::Copied)
            | ConstantKind::Static { mutable: false, .. }
            | ConstantKind::ThreadLocal(_) => None,
        };
        Some(self.isolated_made(
            constant.symbol,
            Declaration::StaticComputed {
                name,
                ty,
                get: vec![Statement::Return(Some(read))],
                set: written,
            },
        ))
    }

    /// The function `name` that calls `function`, which `path` names, with what it is handed.
    fn reexported_function(
        &self,
        function: &'ir Function,
        name: String,
        path: &[String],
        reexport: &Reexport,
    ) -> Option<Declaration> {
        let span = reexport.span;
        let empty = Body::empty(span);
        let (mut signature, mut lowering) =
            self.member_signature(function, Member::Module, name, span, &empty)?;
        let mut params = Vec::new();
        let whose = self.writer_of(function);
        for (position, ty) in function.parameter_types().iter().enumerate() {
            let place = member_place(self.context, function, position);
            params.push(Param {
                escaping: true,
                label: None,
                name: lowering.fresh(&format!("value{position}")),
                ty: match place {
                    Some(pointee) => self.swift_inout_type(pointee, Some(span))?,
                    // It takes and gives what the function it calls does, as that is written.
                    None => self.written_for(whose, || {
                        self.slot_type(function, Slot::Parameter(position), ty, span)
                    })?,
                },
                inout: place.is_some(),
            });
        }
        self.trailing_params(function, Member::Module, &mut signature, &mut params);
        let Signature {
            name, witnesses, ..
        } = signature;
        let call = Expression::qualified(path)?.call_with(forwarded(&params));
        let throws = !self.context.nothrow.contains(&function.symbol);
        Some(Declaration::Function(SwiftFunction {
            name,
            is_static: true,
            generics: witnesses.generics,
            params,
            throws: throws.then(panics),
            output: self.written_for(whose, || {
                self.slot_type(function, Slot::Output, &function.output, span)
            })?,
            requirements: witnesses.requirements,
            body: Some(vec![Statement::Return(Some(if throws {
                call.tried()
            } else {
                call
            }))]),
        }))
    }
}
