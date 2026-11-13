//! What a standard function drops inside the library, which the back end runs the glue of.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::ownership::Drops;
use rydshift_ir::types::Type;

use crate::body::Lowering;

impl Lowering<'_, '_> {
    /// Whether `item`, called with `arguments`, may drop a value with glue inside the library:
    /// what it says it drops of what it is handed.
    pub(super) fn drops_glue(
        &self,
        item: StdItem,
        call: &Call,
        arguments: &[Expression],
        expression: &Expression,
    ) -> Option<bool> {
        let span = expression.span;
        let receiver = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references());
        match item.drops() {
            Drops::Nothing => Some(false),
            // What a function drops may be behind a `&mut` it is handed, as a vector's `truncate`
            // drops the elements it cuts.
            Drops::Anything => {
                let types = call
                    .type_arguments
                    .iter()
                    .chain(arguments.iter().map(|argument| match &argument.ty {
                        Type::Reference {
                            mutable: true,
                            pointee,
                        } => pointee,
                        ty => ty,
                    }))
                    .chain(std::iter::once(&expression.ty));
                for ty in types {
                    if self.module.has_glue(ty, span)? {
                        return Some(true);
                    }
                }
                Some(false)
            }
            Drops::Argument(position) => match arguments.get(position) {
                Some(argument) => self.module.has_glue(&argument.ty, span),
                None => Some(false),
            },
            Drops::ReceiverPart(part) => match receiver {
                Some(Type::Std(StdType::Option | StdType::Result, parts)) => {
                    match parts.get(part) {
                        Some(part) => self.module.has_glue(part, span),
                        None => Some(false),
                    }
                }
                Some(_) | None => Some(false),
            },
            // What an iterator holds besides its items is dropped with it, once a method that
            // consumes it is done.
            Drops::Items => match receiver.and_then(Type::iterator_item) {
                Some(item) => self.module.has_glue(item, span),
                None => match receiver {
                    Some(receiver) => self.module.has_glue(receiver, span),
                    None => Some(false),
                },
            },
        }
    }
}
