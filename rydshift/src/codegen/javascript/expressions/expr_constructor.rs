use super::JsCodegen;
use crate::codegen::Codegen;
use crate::codegen::javascript::shim_tracker::ShimType;
use crate::registry::ResolvedType;
use crate::semantic::ResolvedExpression;
use oxc_allocator::{ArenaVec, IntoIn};
use oxc_ast::ast::{Argument, BinaryOperator, Expression, Ident, IdentifierName, NumberBase};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    /// Compile standard library type constructor
    pub(crate) fn compile_std_type_constructor(
        &self,
        type_name: &str,
        method_name: &str,
        args: &[ResolvedExpression],
        _resolved_type: &ResolvedType,
    ) -> Expression<'a> {
        match (type_name, method_name) {
            ("Vec", "new" | "default" | "with_capacity") => {
                self.shim_tracker().mark_used(ShimType::Vec);
                self.static_constructor_call("Vec", "new", [])
            }
            ("String", "new" | "default") => Expression::new_string_literal(SPAN, "", None, self),
            ("String", "from") => args.first().map_or_else(
                || Expression::new_string_literal(SPAN, "", None, self),
                |arg| self.compile_expr(arg),
            ),
            ("HashMap", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::HashMap);
                self.static_constructor_call("HashMap", "new", [])
            }
            ("BTreeMap", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::BTreeMap);
                self.static_constructor_call("BTreeMap", "new", [])
            }
            ("HashSet", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::HashSet);
                self.static_constructor_call("HashSet", "new", [])
            }
            ("BTreeSet", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::BTreeSet);
                self.static_constructor_call("BTreeSet", "new", [])
            }
            ("VecDeque", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::VecDeque);
                self.static_constructor_call("VecDeque", "new", [])
            }
            ("LinkedList", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::LinkedList);
                self.static_constructor_call("LinkedList", "new", [])
            }
            ("BinaryHeap", "new" | "default") => {
                self.shim_tracker().mark_used(ShimType::BinaryHeap);
                self.static_constructor_call("BinaryHeap", "new", [])
            }
            ("Vec", "from") => {
                self.shim_tracker().mark_used(ShimType::Vec);
                self.static_constructor_call("Vec", "from", self.first_compiled_arg(args))
            }
            ("VecDeque", "from") => {
                self.shim_tracker().mark_used(ShimType::VecDeque);
                self.new_constructor("VecDeque", self.first_compiled_arg(args))
            }
            ("LinkedList", "from") => {
                self.shim_tracker().mark_used(ShimType::LinkedList);
                self.new_constructor("LinkedList", self.first_compiled_arg(args))
            }
            ("BinaryHeap", "from") => {
                self.shim_tracker().mark_used(ShimType::BinaryHeap);
                self.new_constructor("BinaryHeap", self.first_compiled_arg(args))
            }
            ("HashMap", "from") => {
                self.shim_tracker().mark_used(ShimType::HashMap);
                self.new_constructor("HashMap", self.first_compiled_arg(args))
            }
            ("BTreeMap", "from") => {
                self.shim_tracker().mark_used(ShimType::BTreeMap);
                self.new_constructor("BTreeMap", self.first_compiled_arg(args))
            }
            ("HashSet", "from") => {
                self.shim_tracker().mark_used(ShimType::HashSet);
                self.new_constructor("HashSet", self.first_compiled_arg(args))
            }
            ("BTreeSet", "from") => {
                self.shim_tracker().mark_used(ShimType::BTreeSet);
                self.new_constructor("BTreeSet", self.first_compiled_arg(args))
            }
            ("Instant", "now") => self.static_constructor_call("Date", "now", []),
            ("SystemTime", "now") => self.new_constructor("Date", []),
            ("SystemTime", "UNIX_EPOCH") => self.new_constructor(
                "Date",
                [Argument::from(Expression::new_numeric_literal(
                    SPAN,
                    0.0,
                    None,
                    NumberBase::Decimal,
                    self,
                ))],
            ),
            ("Duration", "as_secs") => args.first().map_or_else(
                || self.undefined_expr(),
                |arg| {
                    Expression::new_binary_expression(
                        SPAN,
                        self.compile_expr(arg),
                        BinaryOperator::Division,
                        Expression::new_numeric_literal(
                            SPAN,
                            1000.0,
                            None,
                            NumberBase::Decimal,
                            self,
                        ),
                        self,
                    )
                },
            ),
            ("PhantomData", _) => self.undefined_expr(),
            ("Box" | "Rc" | "Arc" | "RefCell" | "Cell" | "Mutex" | "RwLock", "new") => args
                .first()
                .map_or_else(|| self.undefined_expr(), |arg| self.compile_expr(arg)),
            ("i64" | "u64" | "i128" | "u128", "from") => args.first().map_or_else(
                || self.undefined_expr(),
                |arg| {
                    Expression::new_call_expression(
                        SPAN,
                        Expression::new_identifier(SPAN, "BigInt", self),
                        None,
                        [Argument::from(self.compile_expr(arg))],
                        false,
                        self,
                    )
                },
            ),
            (
                "i8" | "i16" | "i32" | "u8" | "u16" | "u32" | "usize" | "isize" | "f32" | "f64"
                | "bool" | "char",
                "from",
            ) => args
                .first()
                .map_or_else(|| self.undefined_expr(), |arg| self.compile_expr(arg)),
            _ => self.undefined_expr(),
        }
    }

    fn first_compiled_arg(&self, args: &[ResolvedExpression]) -> ArenaVec<'a, Argument<'a>> {
        ArenaVec::from_iter_in(
            args.first()
                .map(|arg| Argument::from(self.compile_expr(arg))),
            self,
        )
    }

    fn static_constructor_call(
        &self,
        type_name: &str,
        method_name: &str,
        args: impl IntoIn<'a, ArenaVec<'a, Argument<'a>>>,
    ) -> Expression<'a> {
        Expression::new_call_expression(
            SPAN,
            Expression::new_static_member_expression(
                SPAN,
                Expression::new_identifier(SPAN, Ident::from_str_in(type_name, self), self),
                IdentifierName::new(SPAN, Ident::from_str_in(method_name, self), self),
                false,
                self,
            ),
            None,
            args,
            false,
            self,
        )
    }

    fn new_constructor(
        &self,
        type_name: &str,
        args: impl IntoIn<'a, ArenaVec<'a, Argument<'a>>>,
    ) -> Expression<'a> {
        Expression::new_new_expression(
            SPAN,
            Expression::new_identifier(SPAN, Ident::from_str_in(type_name, self), self),
            None,
            args,
            self,
        )
    }
}
