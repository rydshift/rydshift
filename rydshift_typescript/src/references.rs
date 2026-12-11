//! Which name a module of the output gives an item of the crate, importing it where it is
//! another module's.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::symbol::{SpanId, SymbolId};

use super::TsCodegen;
use super::naming::records::RecordForm;

impl<'a> TsCodegen<'_, 'a> {
    /// The key a field of the type `adt` has in the object that is a value of the type.
    pub(super) fn field_key(
        &self,
        adt: SymbolId,
        variant: usize,
        field: usize,
        span: SpanId,
    ) -> String {
        match self.naming.fields.get(&(adt, variant, field)) {
            Some(key) => key.clone(),
            None => {
                self.error(
                    span,
                    "rydshift: a field of a type whose fields are not named",
                );
                field.to_string()
            }
        }
    }

    /// The expression naming an item of the crate from this module.
    pub(super) fn symbol(&self, id: SymbolId, span: SpanId) -> JsExpression<'a> {
        let (Some(symbol), Some(name)) = (self.krate.symbols.get(id), self.naming.symbols.get(&id))
        else {
            return self.rejected(
                span,
                format!(
                    "rydshift: reference to `{}`, an item that was not generated",
                    self.symbol_name(id)
                ),
            );
        };
        let binding = &name.binding;
        // An inherent method is a member of its type's namespace, which is the type's module's
        // wherever the impl is written.
        let home = self
            .krate
            .symbols
            .get(name.host)
            .map_or(symbol.module, |host| host.module);
        if home == self.module.id && !self.beside.get() {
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

    pub(super) fn type_name(&self, id: SymbolId, span: SpanId) -> String {
        let (Some(symbol), Some(name)) = (self.krate.symbols.get(id), self.naming.symbols.get(&id))
        else {
            self.error(
                span,
                format!(
                    "rydshift: reference to `{}`, a type that was not generated",
                    self.symbol_name(id)
                ),
            );
            return "never".to_string();
        };
        if symbol.module == self.module.id && !self.beside.get() {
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

    /// The name of the record type `form` of the trait `id` in this module, importing it where
    /// it is another module's.
    pub(super) fn record_name(&self, id: SymbolId, form: RecordForm, span: SpanId) -> String {
        let (Some(symbol), Some(names)) =
            (self.krate.symbols.get(id), self.naming.records.get(&id))
        else {
            self.error(
                span,
                "rydshift: reference to the record of a trait that was not named",
            );
            return "never".to_string();
        };
        let binding = names.get(form);
        if symbol.module == self.module.id && !self.beside.get() {
            return binding.to_owned();
        }
        self.record_imports
            .borrow_mut()
            .entry((id, form))
            .or_insert_with(|| self.names.borrow_mut().fresh(binding))
            .clone()
    }

    /// The name this module refers to `name` by, an interface of a type the impl `implementation`
    /// gives: every module exports its interfaces, which another names in proofs of the impl.
    pub(super) fn lambda_reference(&self, implementation: SymbolId, name: String) -> String {
        let Some(symbol) = self.krate.symbols.get(implementation) else {
            return name;
        };
        if symbol.module == self.module.id && !self.beside.get() {
            return name;
        }
        self.lambda_imports
            .borrow_mut()
            .entry((implementation, name))
            .or_insert_with_key(|(_, name)| self.names.borrow_mut().fresh(name))
            .clone()
    }

    /// The name `id` is written by, or the symbol's place where the crate has no such item.
    /// The path of the item `id`, from its crate's name, for a diagnostic.
    fn symbol_name(&self, id: SymbolId) -> String {
        let Some(symbol) = self.krate.symbols.get(id) else {
            return format!("symbol {}", id.index);
        };
        let crate_name = if id.krate == self.krate.key {
            Some(self.krate.name.as_str())
        } else {
            self.krate
                .linked_crate(id.krate)
                .map(|linked| linked.name.as_str())
        };
        let module = match self.krate.all_modules() {
            Ok(mut modules) => modules.find(|module| module.id == symbol.module),
            Err(error) => return format!("{} (its module cannot be read: {error})", symbol.name),
        };
        crate_name
            .into_iter()
            .chain(
                module
                    .into_iter()
                    .flat_map(|module| module.path.iter().map(String::as_str)),
            )
            .chain(std::iter::once(symbol.name.as_str()))
            .collect::<Vec<_>>()
            .join("::")
    }
}
