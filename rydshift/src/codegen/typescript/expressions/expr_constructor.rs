use super::TsCodegen;
use crate::codegen::Codegen;
use crate::codegen::typescript::shim_tracker::ShimType;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{GenericParam, GenericType, ResolvedType};
use crate::semantic::ResolvedExpression;
use oxc_allocator::{Box as ArenaBox, GetAllocator, Vec as ArenaVec};
use oxc_ast::ast::{
    Argument, BinaryOperator, Expression, NumberBase, TSTypeParameterInstantiation,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    fn extract_type_args(
        &self,
        resolved_type: &ResolvedType,
    ) -> Option<ArenaBox<'a, TSTypeParameterInstantiation<'a>>> {
        let ResolvedType::Generic(GenericType { params, .. }) = resolved_type else {
            return None;
        };
        let type_compiler = TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
        let types = ArenaVec::from_iter_in(
            params.iter().filter_map(|param| {
                let GenericParam::Type(param_type) = param else {
                    return None;
                };
                (param_type != &ResolvedType::Unknown).then(|| type_compiler.compile(param_type))
            }),
            self,
        );
        (!types.is_empty()).then(|| TSTypeParameterInstantiation::boxed(SPAN, types, self))
    }

    fn first_compiled_argument(&self, args: &[ResolvedExpression]) -> ArenaVec<'a, Argument<'a>> {
        ArenaVec::from_iter_in(
            args.first()
                .map(|arg| Argument::from(self.compile_expr(arg))),
            self,
        )
    }

    fn construct_collection(
        &self,
        type_name: &'static str,
        args: &[ResolvedExpression],
        resolved_type: &ResolvedType,
    ) -> Expression<'a> {
        Expression::new_new_expression(
            SPAN,
            Expression::new_identifier(SPAN, type_name, self),
            self.extract_type_args(resolved_type),
            self.first_compiled_argument(args),
            self,
        )
    }

    pub(crate) fn compile_std_type_constructor(
        &self,
        type_name: &str,
        method_name: &str,
        args: &[ResolvedExpression],
        resolved_type: &ResolvedType,
    ) -> Expression<'a> {
        match (type_name, method_name) {
            ("Vec", "new" | "default" | "with_capacity") => {
                self.shim_tracker().mark_used(ShimType::Vec);
                self.static_method_call(
                    "Vec",
                    "new",
                    ArenaVec::new_in(self),
                    self.extract_type_args(resolved_type),
                )
            }
            ("String", "new" | "default") => Expression::new_string_literal(SPAN, "", None, self),
            ("String", "from") => args.first().map_or_else(
                || Expression::new_string_literal(SPAN, "", None, self),
                |arg| self.compile_expr(arg),
            ),
            ("HashMap", "new" | "default")
            | ("BTreeMap", "new" | "default")
            | ("HashSet", "new" | "default")
            | ("BTreeSet", "new" | "default")
            | ("VecDeque", "new" | "default")
            | ("LinkedList", "new" | "default")
            | ("BinaryHeap", "new" | "default") => {
                let shim = match type_name {
                    "HashMap" => ShimType::HashMap,
                    "BTreeMap" => ShimType::BTreeMap,
                    "HashSet" => ShimType::HashSet,
                    "BTreeSet" => ShimType::BTreeSet,
                    "VecDeque" => ShimType::VecDeque,
                    "LinkedList" => ShimType::LinkedList,
                    _ => ShimType::BinaryHeap,
                };
                self.shim_tracker().mark_used(shim);
                self.static_method_call(
                    type_name,
                    "new",
                    ArenaVec::new_in(self),
                    self.extract_type_args(resolved_type),
                )
            }
            ("Vec", "from") => {
                self.shim_tracker().mark_used(ShimType::Vec);
                self.static_method_call(
                    "Vec",
                    "from",
                    self.first_compiled_argument(args),
                    self.extract_type_args(resolved_type),
                )
            }
            ("VecDeque", "from")
            | ("LinkedList", "from")
            | ("BinaryHeap", "from")
            | ("HashMap", "from")
            | ("BTreeMap", "from")
            | ("HashSet", "from")
            | ("BTreeSet", "from") => {
                let shim = match type_name {
                    "VecDeque" => ShimType::VecDeque,
                    "LinkedList" => ShimType::LinkedList,
                    "BinaryHeap" => ShimType::BinaryHeap,
                    "HashMap" => ShimType::HashMap,
                    "BTreeMap" => ShimType::BTreeMap,
                    "HashSet" => ShimType::HashSet,
                    _ => ShimType::BTreeSet,
                };
                self.shim_tracker().mark_used(shim);
                match type_name {
                    "VecDeque" => self.construct_collection("VecDeque", args, resolved_type),
                    "LinkedList" => self.construct_collection("LinkedList", args, resolved_type),
                    "BinaryHeap" => self.construct_collection("BinaryHeap", args, resolved_type),
                    "HashMap" => self.construct_collection("HashMap", args, resolved_type),
                    "BTreeMap" => self.construct_collection("BTreeMap", args, resolved_type),
                    "HashSet" => self.construct_collection("HashSet", args, resolved_type),
                    _ => self.construct_collection("BTreeSet", args, resolved_type),
                }
            }
            ("Instant", "now") => {
                self.static_method_call("Date", "now", ArenaVec::new_in(self), None)
            }
            ("SystemTime", "now") => Expression::new_new_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Date", self),
                None,
                [],
                self,
            ),
            ("SystemTime", "UNIX_EPOCH") => Expression::new_new_expression(
                SPAN,
                Expression::new_identifier(SPAN, "Date", self),
                None,
                [Argument::from(Expression::new_numeric_literal(
                    SPAN,
                    0.0,
                    None,
                    NumberBase::Decimal,
                    self,
                ))],
                self,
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
}
