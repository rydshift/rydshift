//! The type arguments an adapter's call writes out.

use oxc_ast::ast::TSType;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::types::Type;

use crate::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// The type arguments of an adapter whose types its arguments do not say: what `flatten`
    /// and `flat_map` flatten into, the state of a `scan`, whose initial value may be a literal,
    /// and the items one takes where they are generic borrows, which generic code holds as
    /// either form while a slice's `iter_mut` yields references. They are the class's own, from
    /// the type of what it makes.
    pub(super) fn adapter_type_arguments(
        &self,
        function: IterFunction,
        output: &Type,
    ) -> Vec<TSType<'a>> {
        let (kind, arguments) = match output {
            Type::Std(StdType::Iterated(kind), arguments) => (*kind, arguments),
            Type::Std(StdType::Peekable, arguments)
                if function == IterFunction::Peekable
                    && let Some(item) = arguments.first()
                    && self.generic_reference(item) =>
            {
                return vec![self.compile_type(item)];
            }
            _ => return Vec::new(),
        };
        // `enumerate` takes the items alone, whatever counts them.
        if kind == StdIterator::Enumerate
            && let Some(Type::Tuple(parts)) = arguments.first()
            && let Some(item) = parts.get(1)
            && self.generic_reference(item)
        {
            return vec![self.compile_type(item)];
        }
        if function.flattens()
            || function == IterFunction::Scan
            || taken_items(kind, arguments).any(|taken| self.generic_reference(taken))
        {
            let mut types = self.iterated_class(kind, arguments).1;
            if function == IterFunction::Scan {
                types.pop();
            }
            types
        } else {
            Vec::new()
        }
    }
}

/// The items an adapter of `kind`, at `arguments`, takes of what it adapts, where its class is
/// generic at them.
fn taken_items(kind: StdIterator, arguments: &[Type]) -> impl Iterator<Item = &Type> {
    let items = match arguments.first() {
        Some(Type::Tuple(parts)) if kind == StdIterator::Zip => parts.as_slice(),
        Some(_)
            if matches!(
                kind,
                StdIterator::Map | StdIterator::FilterMap | StdIterator::MapWhile
            ) =>
        {
            arguments.get(1..2).unwrap_or_default()
        }
        Some(_)
            if matches!(
                kind,
                StdIterator::Chain
                    | StdIterator::Filter
                    | StdIterator::Fuse
                    | StdIterator::Inspect
                    | StdIterator::Rev
                    | StdIterator::Skip
                    | StdIterator::SkipWhile
                    | StdIterator::StepBy
                    | StdIterator::Take
                    | StdIterator::TakeWhile
            ) =>
        {
            arguments.get(..1).unwrap_or_default()
        }
        Some(_) | None => &[],
    };
    items.iter()
}
