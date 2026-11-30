//! The entry of a binary's root file, `@main`, and how what `main` gives ends the process.

use rydshift_ir::std_sites::{self, SiteFamily};
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::translation::Panics;
use rydshift_ir::{CrateKind, Termination};

use crate::SwiftCodegen;
use crate::body::locations::path_literal;
use crate::paths;
use crate::runtime::thrown::panics;
use crate::runtime::{LayoutName, Runtime};
use crate::swift::{
    Argument, Declaration, Expression, Function, Literal, Statement, Type as SwiftType,
};
use crate::witnesses::names::type_id_value;

/// The static of a crate's root module that holds its table of the standard library's panic
/// locations.
pub(crate) const STD_LOCATIONS: &str = "_stdLocations";

impl SwiftCodegen<'_> {
    /// The entry of the root module of a binary, which runs its `main` through the runtime's
    /// `Process` and ends the process by what it gives; nothing for any other module.
    pub(super) fn entry_declaration(&self) -> Option<Option<Declaration>> {
        let CrateKind::Binary { entry: Some(entry) } = &self.context.krate.kind else {
            return Some(None);
        };
        let Some(symbol) = self.context.krate.symbols.get(entry.symbol) else {
            self.error_unplaced("rydshift: a binary entry has no symbol");
            return None;
        };
        if symbol.module != self.module.id {
            return Some(None);
        }
        let Some((_, main)) = self.context.index.function(entry.symbol) else {
            self.error(
                symbol.span,
                "rydshift: a binary entry the crate does not declare",
            );
            return None;
        };
        let report = self.termination_report(&entry.termination, symbol.span)?;
        let run = Expression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: self.swift_type(&main.output, Some(symbol.span))?,
            body: vec![Statement::Return(Some(
                Expression::path("crate", &["main"])
                    .call(Vec::new())
                    .tried(),
            ))],
        };
        // A profile that aborts on a panic is the program's: it is set before anything runs.
        let strategy = match self.context.krate.program.panics {
            Panics::Throw => None,
            Panics::Abort => Some("abortOnPanic"),
            Panics::ImmediateAbort => Some("abortImmediatelyOnPanic"),
        };
        // Where the standard library's own panics are reported, which a panic reads from then on.
        let mut body = vec![Statement::Expression(
            Runtime::StdLocations
                .value()
                .member("set")
                .call(vec![Expression::path(paths::ROOT, &[STD_LOCATIONS])]),
        )];
        body.extend(strategy.map(|setting| {
            Statement::Expression(Runtime::Panics.value().member(setting).call(Vec::new()))
        }));
        body.push(Statement::Expression(
            Runtime::Process
                .value()
                .member("runReporting")
                .call(vec![run, report]),
        ));
        Some(Some(Declaration::Entry(Function {
            name: "main".to_owned(),
            is_static: true,
            generics: Vec::new(),
            params: Vec::new(),
            throws: None,
            output: SwiftType::unit(),
            requirements: Vec::new(),
            body: Some(body),
        })))
    }

    /// The table of where the standard library's own panics are reported, as the build's rustc
    /// placed them: a static of the root module of each crate of the package, which the program's
    /// entry sets.
    pub(super) fn std_locations_declaration(&self) -> Option<Declaration> {
        // A dependency carries no table: the program's own crate sets the one it runs with.
        let source = self.context.krate.std_source.as_ref()?.path();
        let mut collections = Vec::new();
        let mut slices = Vec::new();
        let mut iterators = Vec::new();
        let mut text = Vec::new();
        let mut library = Vec::new();
        for site in StdPanicSite::all() {
            let (file, line, column) = std_sites::location(site);
            let value = path_literal(&file.path(source), line, column);
            let (family, field) = site.member();
            let fields = match family {
                SiteFamily::Collections => &mut collections,
                SiteFamily::Slices => &mut slices,
                SiteFamily::Iterators => &mut iterators,
                SiteFamily::Text => &mut text,
                SiteFamily::Library => &mut library,
            };
            fields.push(Argument {
                label: Some(field),
                value,
            });
        }
        let family = |name, fields| {
            let ty = SwiftType::named(crate::runtime::MODULE, &[name]);
            Expression::TypeName(ty).call_with(fields)
        };
        let mut fields = vec![
            Argument {
                label: Some("collections".to_owned()),
                value: family("CollectionsLocations", collections),
            },
            Argument {
                label: Some("slices".to_owned()),
                value: family("SlicesLocations", slices),
            },
            Argument {
                label: Some("iterators".to_owned()),
                value: family("IteratorsLocations", iterators),
            },
            Argument {
                label: Some("text".to_owned()),
                value: family("TextLocations", text),
            },
            Argument {
                label: Some("library".to_owned()),
                value: family("LibraryLocations", library),
            },
        ];
        // The payloads' identities, which the crate has where it reaches `String`.
        if let Some(identities) = &self.context.krate.payload_identities {
            let payloads = Expression::TypeName(Runtime::PayloadIdentities.ty(Vec::new()))
                .call_with(vec![
                    Argument {
                        label: Some("staticStr".to_owned()),
                        value: type_id_value(identities.static_str),
                    },
                    Argument {
                        label: Some("string".to_owned()),
                        value: type_id_value(identities.string),
                    },
                ]);
            fields.push(Argument {
                label: Some("payloads".to_owned()),
                value: payloads,
            });
        }
        // rustc's identity of each instance of a composed type generic code reads the identity
        // of, flattened as the runtime's `ComposedIdentities` reads it.
        if !self.context.krate.composed_identities.is_empty() {
            let mut words = Vec::new();
            for entry in &self.context.krate.composed_identities {
                words.extend([entry.template.low(), entry.template.high()]);
                words.push(u64::try_from(entry.atoms.len()).unwrap_or(u64::MAX));
                for atom in &entry.atoms {
                    words.extend([atom.low(), atom.high()]);
                }
                words.extend([entry.identity.low(), entry.identity.high()]);
            }
            let words = words
                .into_iter()
                .map(|word| {
                    Expression::Literal(Literal::Integer {
                        magnitude: u128::from(word),
                        negative: false,
                    })
                })
                .collect();
            fields.push(Argument {
                label: Some("identities".to_owned()),
                value: Expression::TypeName(
                    Runtime::Layout(LayoutName::ComposedIdentities).ty(Vec::new()),
                )
                .call(vec![Expression::Array(words)]),
            });
        }
        // The layout of each instance generic code is handed from the table, of the module's enum
        // of each.
        let tabled: Vec<Expression> = self
            .context
            .krate
            .composed_identities
            .iter()
            .filter_map(|entry| {
                let layout = entry.layout.as_ref()?;
                let atoms = entry
                    .atoms
                    .iter()
                    .map(|atom| type_id_value(*atom))
                    .collect();
                Some(Expression::Tuple(vec![
                    type_id_value(entry.template),
                    Expression::Array(atoms),
                    Expression::TypeName(Runtime::Layout(LayoutName::TabledLayout).ty(Vec::new()))
                        .call_with(vec![Argument {
                            label: Some("of".to_owned()),
                            value: Expression::Metatype(self.known_layout_kind(layout)),
                        }]),
                ]))
            })
            .collect();
        if !tabled.is_empty() {
            fields.push(Argument {
                label: Some("layouts".to_owned()),
                value: Expression::TypeName(
                    Runtime::Layout(LayoutName::TabledLayouts).ty(Vec::new()),
                )
                .call(vec![Expression::Array(tabled)]),
            });
        }
        let ty = Runtime::StdLocations.ty(Vec::new());
        Some(Declaration::Static {
            name: STD_LOCATIONS.to_owned(),
            ty: ty.clone(),
            value: Expression::TypeName(ty).call_with(fields),
        })
    }

    /// What gives the status a value `main` gives ends the process with, by its termination.
    fn termination_report(&self, termination: &Termination, span: SpanId) -> Option<Expression> {
        let process = Runtime::Process.value();
        Some(match termination {
            Termination::Unit => process.member("reportUnit"),
            Termination::ExitCode => process.member("reportExitCode"),
            Termination::Result { ok, error } => process.member("reportResult").call(vec![
                self.termination_report(ok, span)?,
                Expression::Metatype(self.witness_type(error, span)?),
            ]),
        })
    }
}
