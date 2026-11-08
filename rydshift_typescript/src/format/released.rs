//! A closure that owns a value with a destructor, handed by value to a standard function that
//! keeps no hold of it: Rust drops it as the function returns, called or not, and as a panic
//! unwinds out of it. One the function keeps is in its output or in another argument it writes,
//! or goes to another thread or the panic hook, which drop it themselves.

use std::cell::Cell;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdItem;
use rydshift_ir::std_item::thread::ThreadFunction;
use rydshift_ir::std_item::unwind::UnwindFunction;
use rydshift_ir::types::Type;

use super::super::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// Each of `values`, of `arguments`, that is a closure `item` lets go of, held in a constant
    /// of its own, with its type.
    pub(super) fn released_closures(
        &self,
        item: StdItem,
        arguments: &[&Expression],
        output: &Type,
        values: &mut [JsExpression<'a>],
    ) -> Vec<(String, Type)> {
        if keeps_closures(item) {
            return Vec::new();
        }
        let mut released = Vec::new();
        for (position, (argument, value)) in arguments.iter().zip(values.iter_mut()).enumerate() {
            let ty = &argument.ty;
            let kept = occurs(ty, output)
                || arguments
                    .iter()
                    .enumerate()
                    .any(|(other, held)| other != position && occurs(ty, &held.ty));
            if !matches!(ty, Type::Function { .. }) || kept || !self.needs_drop(ty) {
                continue;
            }
            let made = std::mem::replace(value, self.js.undefined());
            let name = self.spill("closure", made, ty);
            *value = self.js.ident(&name);
            released.push((name, ty.clone()));
        }
        released
    }

    /// `made`, of `output`, then the drop of each of `released`, which a panic of `made` runs
    /// as it unwinds.
    pub(super) fn closures_released(
        &self,
        made: JsExpression<'a>,
        released: &[(String, Type)],
        output: &Type,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let drops: Vec<_> = released
            .iter()
            .filter_map(|(name, ty)| self.drop_call(ty, js.ident(name)))
            .collect();
        if drops.is_empty() {
            return made;
        }
        let slot = self.temp("v");
        self.push(js.let_decl(&slot, Some(self.compile_type(output)), None, false));
        let assigned = js.expr_stmt(js.assign(js.target_ident(&slot), made));
        self.push(self.cleanup(vec![assigned], drops));
        js.ident(&slot)
    }
}

/// Whether `part` is `within` or a part of it.
fn occurs(part: &Type, within: &Type) -> bool {
    let found = Cell::new(false);
    within.replaced(&|candidate| {
        if candidate == part {
            found.set(true);
        }
        None
    });
    found.get()
}

/// Whether `item` hands the closures it takes to what drops them later: a thread it starts, or
/// the panic hook.
fn keeps_closures(item: StdItem) -> bool {
    matches!(
        item,
        StdItem::Thread(
            ThreadFunction::Spawn
                | ThreadFunction::ScopeSpawn
                | ThreadFunction::BuilderSpawn
                | ThreadFunction::BuilderSpawnScoped
        ) | StdItem::Unwind(UnwindFunction::SetHook)
    )
}
