//! The glue a map's or a set's calls hand: of what makes its hashers, and of its keys and values.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::types::Type;

use super::super::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// The glue of the state that makes the hashers of `table`, a hash map or set of `kind`,
    /// when it has any.
    pub(super) fn hasher_state_glue(
        &self,
        kind: CollectionKind,
        table: &Type,
    ) -> Option<JsExpression<'a>> {
        let position = match kind {
            CollectionKind::HashMap => 2,
            CollectionKind::HashSet => 1,
            CollectionKind::BTreeMap
            | CollectionKind::BTreeSet
            | CollectionKind::VecDeque
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => return None,
        };
        let Type::Std(_, parts) = table.peel_references() else {
            return None;
        };
        self.drop_function(parts.get(position)?)
    }

    /// What a map turned into an iterator of its entries, or of its keys or its values, is
    /// handed: a hash map the glue of what made its hashers, which it drops then, and each the
    /// glue of its keys and values, which drop with the iterator or as their other half is
    /// taken. A part with no glue is handed as `undefined` where a later one is handed.
    pub(super) fn map_by_value_glue(
        &self,
        kind: CollectionKind,
        table: &Type,
    ) -> Vec<JsExpression<'a>> {
        let Type::Std(_, parts) = table.peel_references() else {
            return Vec::new();
        };
        let state = self.hasher_state_glue(kind, table);
        let entries = self.entry_glue(parts.first(), parts.get(1));
        match (kind, state, entries) {
            (CollectionKind::HashMap, state, Some(entries)) => {
                vec![state.unwrap_or_else(|| self.js.undefined()), entries]
            }
            (CollectionKind::HashMap, state, None) => state.into_iter().collect(),
            (
                CollectionKind::BTreeMap
                | CollectionKind::HashSet
                | CollectionKind::BTreeSet
                | CollectionKind::VecDeque
                | CollectionKind::BinaryHeap
                | CollectionKind::LinkedList,
                _,
                entries,
            ) => entries.into_iter().collect(),
        }
    }

    /// The glue of the values of the map an entry, the first of `arguments`, is of.
    pub(super) fn entry_value_glue(&self, arguments: &[&Expression]) -> Option<JsExpression<'a>> {
        self.entry_part_glue(arguments, 1)
    }

    /// The glue of the keys of the map an entry, the first of `arguments`, is of.
    pub(super) fn entry_key_glue(&self, arguments: &[&Expression]) -> Option<JsExpression<'a>> {
        self.entry_part_glue(arguments, 0)
    }

    /// The glue of the entry's type argument at `position`: its key's, then its value's.
    fn entry_part_glue(
        &self,
        arguments: &[&Expression],
        position: usize,
    ) -> Option<JsExpression<'a>> {
        let Some(Type::Std(StdType::HashEntry(_) | StdType::BTreeEntry(_), parts)) =
            arguments.first().map(|entry| entry.ty.peel_references())
        else {
            return None;
        };
        parts
            .get(position)
            .and_then(|part| self.drop_function(part))
    }
}
