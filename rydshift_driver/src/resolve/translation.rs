//! What decides how each item is translated: `#[rydshift_tool::translate(..)]` on it and on what it is
//! in, the tables of `[translation.modules]` for the modules it is in, then `[translation]`.

use rustc_ast::MetaItemInner;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, LocalDefId};
use rustc_middle::ty::TyCtxt;
use rustc_span::Symbol;
use rustc_target::spec::PanicStrategy;
use rydshift_ir::Program;
use rydshift_ir::decisions::Decided;
use rydshift_ir::operator::Overflow;
use rydshift_ir::translation::{BOUNDS, Bounds, INTEGERS, Integers, Panics, Settings};

use super::Resolver;

/// The path of the attribute: `rydshift_tool::translate`.
const TRANSLATE_PATH: [&str; 2] = ["rydshift_tool", "translate"];

/// Why `written`, a decision that is the program's, is set in no scope narrower than the build.
fn only_for_the_build(written: &str) -> String {
    format!(
        "rydshift: `{written}` is the program's to decide, which every crate of it shares: it is set in `[translation]` alone"
    )
}

/// The path a module is named by after its crate's name, as `[translation.modules]` names it:
/// none for one declared inside an item, as a function or an impl, which no path names.
fn module_path(tcx: TyCtxt<'_>, module: LocalDefId) -> Option<Vec<String>> {
    let mut names = std::iter::successors(Some(module), |current| tcx.opt_local_parent(*current))
        .take_while(|current| *current != CRATE_DEF_ID)
        .map(|current| {
            (tcx.def_kind(current) == DefKind::Mod)
                .then(|| tcx.opt_item_name(current.to_def_id()))
                .flatten()
                .map(|name| name.to_string())
        })
        .collect::<Option<Vec<String>>>()?;
    names.reverse();
    Some(names)
}

impl<'tcx> Resolver<'tcx> {
    /// What the crate decides as every crate of its program does. A panic does what the
    /// profile's `panic` says, unless `[translation]` says otherwise.
    pub(crate) fn program(&self) -> Program {
        self.translation
            .program(match self.tcx.sess.panic_strategy() {
                PanicStrategy::Unwind => Panics::Throw,
                PanicStrategy::Abort => Panics::Abort,
                PanicStrategy::ImmediateAbort => Panics::ImmediateAbort,
            })
    }

    /// Reads every `#[rydshift_tool::translate(..)]` of the crate, so one that means nothing is an
    /// error whether anything is translated with it or not, and checks that each table of
    /// `[translation.modules]` names a module of the crate.
    pub(in crate::resolve) fn read_translation(&self) {
        let tcx = self.tcx;
        let current = self.current.get();
        let definitions = tcx.hir_crate_items(()).definitions();
        for def in
            std::iter::once(CRATE_DEF_ID).chain(definitions.filter(|def| *def != CRATE_DEF_ID))
        {
            self.current
                .set(self.module_of(tcx.parent_module_from_def_id(def).to_local_def_id()));
            let settings = self.attribute_settings(def);
            if !settings.is_empty() {
                // Where a decision is set away from the defaults is in the build's report.
                let mut note = tcx.dcx().struct_span_note(
                    tcx.def_span(def),
                    format!("translated with {}", settings.written().join(", ")),
                );
                note.note("and so is everything in it that sets nothing of its own");
                note.emit();
            }
        }
        self.current.set(current);
        for scoped in &self.translation.modules {
            if let Some(written) = scoped.settings.build_only(&self.translation.declared) {
                self.error_unplaced(format!(
                    "{} (`[translation.modules.\"{}\"]`)",
                    only_for_the_build(&written),
                    scoped.module
                ));
            }
            let names = |module: &LocalDefId| {
                module_path(tcx, *module).as_ref() == Some(&scoped.module.segments)
            };
            let is_module = self.module_ids.keys().any(names);
            if !is_module {
                self.error_unplaced(format!(
                    "rydshift: `[translation.modules.\"{}\"]` names no module of the crate",
                    scoped.module
                ));
            }
        }
        self.caches.translation_ready.set(true);
    }

    /// What `#[rydshift_tool::translate(..)]` on `def` sets. Read once; one that means nothing is
    /// reported, and sets nothing.
    fn attribute_settings(&self, def: LocalDefId) -> Settings {
        if let Some(known) = self.attribute_settings.borrow().get(&def) {
            return known.clone();
        }
        let path = TRANSLATE_PATH.map(Symbol::intern);
        let mut settings = Settings::default();
        for attribute in self.tcx.get_attrs_by_path(def.to_def_id(), &path) {
            let Some(list) = attribute.meta_item_list() else {
                self.error(
                    attribute.span(),
                    "rydshift: a translate attribute is a list: `rydshift_tool::translate(decision = \"strategy\")`",
                );
                continue;
            };
            for entry in &list {
                if let Err(message) = self.set_from(&mut settings, entry) {
                    self.error(entry.span(), format!("rydshift: {message}"));
                } else if let Some(written) = settings.build_only(&self.translation.declared) {
                    self.error(entry.span(), only_for_the_build(&written));
                    settings = settings.scoped(&self.translation.declared);
                }
            }
        }
        self.attribute_settings
            .borrow_mut()
            .insert(def, settings.clone());
        settings
    }

    fn set_from(&self, settings: &mut Settings, entry: &MetaItemInner) -> Result<(), String> {
        let (Some(key), Some(value)) = (entry.name(), entry.value_str()) else {
            return Err("a translate attribute holds `decision = \"strategy\"` entries".to_owned());
        };
        settings.set(key.as_str(), value.as_str(), &self.translation.declared)
    }

    /// What `[translation.modules]` sets for `module`, but what is the program's, which is
    /// reported.
    fn table_settings(&self, module: LocalDefId) -> Settings {
        let path = module_path(self.tcx, module);
        self.translation
            .modules
            .iter()
            .filter(|scoped| path.as_ref() == Some(&scoped.module.segments))
            .fold(Settings::default(), |settings, scoped| {
                settings.within(&scoped.settings)
            })
            .scoped(&self.translation.declared)
    }

    /// What decides the translation of `def`: its own attribute, then that of each item and
    /// module around it from the innermost out, a module's table after its attribute, then
    /// `[translation]`.
    pub(in crate::resolve) fn settings_at(&self, def: LocalDefId) -> Settings {
        let tcx = self.tcx;
        std::iter::successors(Some(def), |current| tcx.opt_local_parent(*current))
            .fold(Settings::default(), |settings, scope| {
                let own = settings.within(&self.attribute_settings(scope));
                match tcx.def_kind(scope) {
                    DefKind::Mod => own.within(&self.table_settings(scope)),
                    _ => own,
                }
            })
            .within(&self.translation.build)
    }

    /// What `settings` decide of an item: an integer operation that overflows does what
    /// `integers` says, or what the crate's `overflow-checks` says where it says nothing of
    /// overflow.
    fn decided(&self, settings: &Settings) -> Decided {
        Decided {
            overflow: match settings.strategy(INTEGERS) {
                Some(Integers::Wrapping) => Overflow::Wrapping,
                Some(Integers::Checked) => Overflow::Checked,
                Some(Integers::Unchecked) => Overflow::Unchecked,
                None if self.tcx.sess.overflow_checks() => Overflow::Checked,
                None => Overflow::Wrapping,
            },
            bounds: settings.strategy(BOUNDS).unwrap_or(Bounds::Checked),
            chosen: settings.narrowed_chosen(&self.translation.declared),
        }
    }

    /// What the crate's items are translated with where nothing narrower than `[translation]`
    /// says otherwise.
    pub(in crate::resolve) fn crate_decided(&self) -> Decided {
        self.decided(&self.translation.build)
    }

    pub(in crate::resolve) fn decided_for(&self, def: LocalDefId) -> Decided {
        if self.caches.translation_ready.get()
            && let Some(cached) = self.caches.decided_for.borrow().get(&def)
        {
            return cached.clone();
        }
        let decided = self.decided(&self.settings_at(def));
        if self.caches.translation_ready.get() {
            self.caches
                .decided_for
                .borrow_mut()
                .insert(def, decided.clone());
        }
        decided
    }

    /// What `def` is translated with, where it is not `crate_wide`, what the rest of the crate
    /// is translated with.
    pub(in crate::resolve) fn decided_at(
        &self,
        def: LocalDefId,
        crate_wide: &Decided,
    ) -> Option<Decided> {
        let decided = self.decided_for(def);
        (decided != *crate_wide).then_some(decided)
    }
}
